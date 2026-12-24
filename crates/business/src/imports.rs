use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use roxmltree::{Document, Node, ParsingOptions};
use sha2::Digest;
use std::{
    collections::{BTreeMap, HashSet},
    io::{Cursor, Read},
};
use zip::ZipArchive;
mod analysis;
mod stream;
pub use analysis::{AnalyticsSpec, ReferenceSpec};
const MAX_BYTES: usize = 16 * 1024 * 1024;
// Separate limits: ZIP expansion, XML DOM size, and cloned cell materialization.
const MAX_XML: usize = 64 * 1024 * 1024;
const MAX_XML_PART: usize = 8 * 1024 * 1024;
const MAX_MATERIALIZED: usize = 32 * 1024 * 1024;
const MAX_ROWS: usize = 250_000;
const MAX_COLS: usize = 128;
const RULE: &str = "gl-native-v2";
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportSource {
    pub file_name: String,
    pub content_base64: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportFormat {
    pub header_row: usize,
    pub delimiter: String,
    pub encoding: String,
    pub sheet: Option<String>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportSpec {
    pub format: ImportFormat,
    pub account: usize,
    pub date: usize,
    pub label: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_ref: Option<usize>,
    pub mode: String,
    pub debit: Option<usize>,
    pub credit: Option<usize>,
    pub amount: Option<usize>,
    pub direction: Option<usize>,
    pub decimal_separator: String,
    pub group_separator: String,
    pub date_format: String,
    pub scale: u32,
}
#[derive(Clone)]
struct Raw {
    row: usize,
    record: Option<usize>,
    cells: Vec<String>,
    formula: HashSet<usize>,
    numeric: HashSet<usize>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    source_row: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_record: Option<usize>,
    account: String,
    date: String,
    label: String,
    journal: String,
    sequence_ref: String,
    debit_minor: String,
    credit_minor: String,
}
struct Parsed {
    candidates: Vec<serde_json::Value>,
    headers: Vec<String>,
    rows: Vec<Raw>,
    sheets: Vec<String>,
    kind: String,
    epoch1904: bool,
    sheet_path: Option<String>,
}
fn err<T>(s: &str) -> Result<T> {
    Err(s.into())
}
fn source(input: ImportSource) -> Result<(String, Zeroizing<Vec<u8>>, String)> {
    let name = text(&input.file_name, 180, true)?;
    if name
        .chars()
        .any(|c| c.is_control() || "/\\:*?<>|".contains(c))
    {
        return err("IMPORT_FILE_NAME");
    }
    let kind = if name.to_ascii_lowercase().ends_with(".csv") {
        "csv"
    } else if name.to_ascii_lowercase().ends_with(".xlsx") {
        "xlsx"
    } else {
        return err("IMPORT_FILE_TYPE");
    };
    if input.content_base64.len() > (MAX_BYTES + 2) / 3 * 4 {
        return err("IMPORT_SIZE");
    }
    let encoded = Zeroizing::new(input.content_base64);
    let bytes = Zeroizing::new(
        STANDARD
            .decode(encoded.as_bytes())
            .map_err(|_| "IMPORT_ENCODING")?,
    );
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return err("IMPORT_SIZE");
    }
    Ok((name, bytes, kind.into()))
}
fn hash(bytes: &[u8]) -> String {
    hex::encode(sha2::Sha256::digest(bytes))
}
fn xml_file(z: &mut ZipArchive<Cursor<&[u8]>>, name: &str, budget: &mut usize) -> Result<String> {
    let mut f = z.by_name(name).map_err(|_| "IMPORT_XLSX_STRUCTURE")?;
    if f.size() > (*budget).min(MAX_XML_PART) as u64 {
        return err("IMPORT_XLSX_LIMIT");
    }
    let mut s = String::new();
    f.by_ref()
        .take(((*budget).min(MAX_XML_PART) + 1) as u64)
        .read_to_string(&mut s)
        .map_err(|_| "IMPORT_XLSX_XML")?;
    if s.len() > (*budget).min(MAX_XML_PART) || s.contains("<!DOCTYPE") || s.contains("<!ENTITY") {
        return err("IMPORT_XLSX_LIMIT");
    }
    *budget -= s.len();
    Ok(s)
}
fn tag(n: Node, name: &str) -> bool {
    n.is_element() && n.tag_name().name() == name
}
fn child_text(n: Node, name: &str) -> String {
    n.children()
        .find(|x| tag(*x, name))
        .and_then(|x| x.text())
        .unwrap_or("")
        .to_string()
}
fn col_ref(r: &str) -> Result<usize> {
    let mut col = 0usize;
    for c in r.bytes().take_while(|c| c.is_ascii_uppercase()) {
        col = col
            .checked_mul(26)
            .and_then(|v| v.checked_add((c - b'A' + 1) as usize))
            .ok_or("IMPORT_COLUMN_LIMIT")?;
    }
    if col == 0 || col > MAX_COLS {
        return err("IMPORT_COLUMN_LIMIT");
    }
    Ok(col - 1)
}
fn parsed_xlsx(
    bytes: &[u8],
    fmt: &ImportFormat,
) -> Result<(Vec<Raw>, Vec<String>, bool, Option<String>)> {
    let mut z = ZipArchive::new(Cursor::new(bytes)).map_err(|_| "IMPORT_XLSX_INVALID")?;
    if z.len() > 2048 {
        return err("IMPORT_XLSX_LIMIT");
    }
    let mut names = HashSet::new();
    let mut total = 0u64;
    for i in 0..z.len() {
        let f = z.by_index(i).map_err(|_| "IMPORT_XLSX_INVALID")?;
        if !names.insert(f.name().to_owned()) {
            return err("IMPORT_XLSX_STRUCTURE");
        }
        total = total.checked_add(f.size()).ok_or("IMPORT_XLSX_LIMIT")?;
        if total > MAX_XML as u64 {
            return err("IMPORT_XLSX_LIMIT");
        }
    }
    let mut budget = MAX_XML;
    let wb = xml_file(&mut z, "xl/workbook.xml", &mut budget)?;
    let rel = xml_file(&mut z, "xl/_rels/workbook.xml.rels", &mut budget)?;
    let w = Document::parse_with_options(
        &wb,
        ParsingOptions {
            nodes_limit: 200_000,
            ..Default::default()
        },
    )
    .map_err(|_| "IMPORT_XLSX_XML")?;
    let r = Document::parse_with_options(
        &rel,
        ParsingOptions {
            nodes_limit: 200_000,
            ..Default::default()
        },
    )
    .map_err(|_| "IMPORT_XLSX_XML")?;
    let epoch = w
        .descendants()
        .find(|n| tag(*n, "workbookPr"))
        .and_then(|n| n.attribute("date1904"))
        .is_some_and(|s| s == "1" || s == "true");
    let sheets: Vec<_> = w.descendants().filter(|n| tag(*n, "sheet")).collect();
    let sheet_names: Vec<String> = sheets
        .iter()
        .filter_map(|n| n.attribute("name").map(str::to_string))
        .collect();
    if sheets.is_empty() || sheet_names.len() != sheets.len() || sheets.len() > 100 {
        return err("IMPORT_XLSX_STRUCTURE");
    }
    let chosen = match &fmt.sheet {
        Some(s) => sheets
            .iter()
            .find(|n| n.attribute("name") == Some(s.as_str()))
            .copied()
            .ok_or("IMPORT_SHEET")?,
        None => sheets[0],
    };
    let rid = chosen
        .attributes()
        .find(|a| a.name() == "id")
        .map(|a| a.value())
        .ok_or("IMPORT_XLSX_STRUCTURE")?;
    let link = r
        .descendants()
        .find(|n| tag(*n, "Relationship") && n.attribute("Id") == Some(rid))
        .ok_or("IMPORT_XLSX_STRUCTURE")?;
    if link.attribute("TargetMode") == Some("External")
        || !link.attribute("Type").unwrap_or("").ends_with("/worksheet")
    {
        return err("IMPORT_XLSX_STRUCTURE");
    }
    let target = link.attribute("Target").ok_or("IMPORT_XLSX_STRUCTURE")?;
    let target = if let Some(t) = target.strip_prefix('/') {
        t.to_string()
    } else {
        format!("xl/{target}")
    };
    if !target.starts_with("xl/worksheets/")
        || target.contains("..")
        || target.contains('\\')
        || !target.ends_with(".xml")
    {
        return err("IMPORT_XLSX_STRUCTURE");
    }
    let shared = if names.contains("xl/sharedStrings.xml") {
        xml_file(&mut z, "xl/sharedStrings.xml", &mut budget)?
    } else {
        "<sst/>".into()
    };
    let ss = Document::parse_with_options(
        &shared,
        ParsingOptions {
            nodes_limit: 200_000,
            ..Default::default()
        },
    )
    .map_err(|_| "IMPORT_XLSX_XML")?;
    let strings: Vec<String> = ss
        .descendants()
        .filter(|n| tag(*n, "si"))
        .map(|n| {
            n.descendants()
                .filter(|x| tag(*x, "t"))
                .filter_map(|x| x.text())
                .collect()
        })
        .collect();
    let sheet = xml_file(&mut z, &target, &mut budget)?;
    let doc = Document::parse_with_options(
        &sheet,
        ParsingOptions {
            nodes_limit: 300_000,
            ..Default::default()
        },
    )
    .map_err(|_| "IMPORT_XLSX_XML")?;
    let mut rows = Vec::new();
    let mut previous = 0;
    let mut materialized = 0usize;
    for row in doc.descendants().filter(|n| tag(*n, "row")) {
        crate::jobs::checkpoint(1)?;
        let physical: usize = row
            .attribute("r")
            .ok_or("IMPORT_XLSX_STRUCTURE")?
            .parse()
            .map_err(|_| "IMPORT_XLSX_STRUCTURE")?;
        if physical <= previous || physical > 1_048_576 {
            return err("IMPORT_XLSX_STRUCTURE");
        }
        previous = physical;
        if rows.len() >= MAX_ROWS + 50 {
            return err("IMPORT_ROW_LIMIT");
        }
        materialized = materialized
            .checked_add(std::mem::size_of::<Raw>())
            .ok_or("IMPORT_XLSX_LIMIT")?;
        if materialized > MAX_MATERIALIZED {
            return err("IMPORT_XLSX_LIMIT");
        }
        let mut raw = Raw {
            row: physical,
            record: None,
            cells: vec![],
            formula: HashSet::new(),
            numeric: HashSet::new(),
        };
        let mut seen = HashSet::new();
        for c in row.children().filter(|n| tag(*n, "c")) {
            let reference = c.attribute("r").ok_or("IMPORT_XLSX_STRUCTURE")?;
            let col = col_ref(reference)?;
            if reference
                .trim_start_matches(|c: char| c.is_ascii_uppercase())
                .parse::<usize>()
                .ok()
                != Some(physical)
                || !seen.insert(col)
            {
                return err("IMPORT_XLSX_STRUCTURE");
            }
            let typ = c.attribute("t").unwrap_or("n");
            let v = child_text(c, "v");
            let val = match typ {
                "s" => strings
                    .get(v.parse::<usize>().map_err(|_| "IMPORT_XLSX_STRUCTURE")?)
                    .ok_or("IMPORT_XLSX_STRUCTURE")?
                    .clone(),
                "inlineStr" => c
                    .descendants()
                    .filter(|n| tag(*n, "t"))
                    .filter_map(|n| n.text())
                    .collect(),
                "n" => {
                    if !v.is_empty() {
                        raw.numeric.insert(col);
                    }
                    v
                }
                "str" | "d" => v,
                _ => {
                    raw.formula.insert(col);
                    v
                }
            };
            if c.children().any(|x| tag(x, "f")) {
                raw.formula.insert(col);
            }
            if val.len() > 131072 {
                return err("IMPORT_CELL_LIMIT");
            }
            // Charge string allocation, sparse columns and per-cell bookkeeping before retaining values.
            let slots = (col + 1).saturating_sub(raw.cells.len());
            materialized = materialized
                .checked_add(val.capacity() + slots * std::mem::size_of::<String>() + 96)
                .ok_or("IMPORT_XLSX_LIMIT")?;
            if materialized > MAX_MATERIALIZED {
                return err("IMPORT_XLSX_LIMIT");
            }
            raw.cells
                .resize(raw.cells.len().max(col + 1), String::new());
            raw.cells[col] = val;
        }
        if !raw.cells.iter().all(|x| x.is_empty()) || !raw.formula.is_empty() {
            rows.push(raw)
        }
    }
    Ok((rows, sheet_names, epoch, Some(target)))
}
fn validate_csv(data: &[u8], delimiter: u8) -> Result<()> {
    let mut state = 0; // start, unquoted, quoted, closed
    for (i, &b) in data.iter().enumerate() {
        if i % 65536 == 0 {
            crate::jobs::checkpoint(0)?;
        }
        state = match (state, b) {
            (0, b'"') => 2,
            (0, b'\r' | b'\n') => 0,
            (0, c) if c == delimiter => 0,
            (0, _) => 1,
            (1, b'"') => return err("IMPORT_CSV_INVALID"),
            (1, b'\r' | b'\n') => 0,
            (1, c) if c == delimiter => 0,
            (1, _) => 1,
            (2, b'"') => 3,
            (2, _) => 2,
            (3, b'"') => 2,
            (3, b'\r' | b'\n') => 0,
            (3, c) if c == delimiter => 0,
            (3, _) => return err("IMPORT_CSV_INVALID"),
            _ => unreachable!(),
        }
    }
    if state == 2 {
        return err("IMPORT_CSV_INVALID");
    }
    Ok(())
}
// Track physical starts of nonblank CSV records while the csv crate consumes bytes.
// Validated quoting means escaped double quotes toggle twice; CRLF is one physical
// newline even when a chunk boundary falls between CR and LF.
struct PhysicalCsv<R> {
    inner: R,
    line: usize,
    at_start: bool,
    quoted: bool,
    prev_cr: bool,
    starts: std::collections::VecDeque<usize>,
}
impl<R: Read> PhysicalCsv<R> {
    fn new(inner: R) -> Self {
        Self {
            inner,
            line: 1,
            at_start: true,
            quoted: false,
            prev_cr: false,
            starts: Default::default(),
        }
    }
    fn next_line(&mut self) -> Result<usize> {
        self.starts
            .pop_front()
            .ok_or("IMPORT_CSV_PROVENANCE".into())
    }
}
impl<R: Read> Read for PhysicalCsv<R> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(out)?;
        for &b in &out[..n] {
            if b != b'\r' && b != b'\n' && self.at_start {
                self.starts.push_back(self.line);
                self.at_start = false;
            }
            if b == b'"' {
                self.quoted = !self.quoted;
            }
            if b == b'\r' || b == b'\n' {
                if b == b'\r' || !self.prev_cr {
                    self.line += 1;
                }
                if !self.quoted {
                    self.at_start = true;
                }
            }
            self.prev_cr = b == b'\r';
        }
        Ok(n)
    }
}
fn parse(bytes: &[u8], kind: &str, fmt: &ImportFormat) -> Result<Parsed> {
    parse_with_row_mode(bytes, kind, fmt, false)
}
fn parse_with_row_mode(
    bytes: &[u8],
    kind: &str,
    fmt: &ImportFormat,
    legacy_csv: bool,
) -> Result<Parsed> {
    if !(1..=50).contains(&fmt.header_row) {
        return err("IMPORT_HEADER");
    }
    let (mut rows, sheets, epoch, sheet_path) = if kind == "xlsx" {
        parsed_xlsx(bytes, fmt)?
    } else {
        let delimiter = match fmt.delimiter.as_str() {
            ";" => b';',
            "," => b',',
            "\t" => b'\t',
            "|" => b'|',
            _ => return err("IMPORT_DELIMITER"),
        };
        let decoded = match fmt.encoding.as_str() {
            "utf-8" => std::str::from_utf8(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes))
                .map_err(|_| "IMPORT_ENCODING")?
                .into(),
            "cp1252" => {
                let (s, _, bad) = encoding_rs::WINDOWS_1252.decode(bytes);
                if bad {
                    return err("IMPORT_ENCODING");
                }
                s
            }
            _ => return err("IMPORT_ENCODING"),
        };
        validate_csv(decoded.as_bytes(), delimiter)?;
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(delimiter)
            .has_headers(false)
            .flexible(true)
            .from_reader(PhysicalCsv::new(decoded.as_bytes()));
        let mut rows = Vec::new();
        let mut i = 0usize;
        let mut r = csv::StringRecord::new();
        while reader
            .read_record(&mut r)
            .map_err(|_| "IMPORT_CSV_INVALID")?
        {
            crate::jobs::checkpoint(1)?;
            let physical = reader.get_mut().next_line()?;
            if i >= MAX_ROWS + 50 {
                return err("IMPORT_ROW_LIMIT");
            }
            if r.len() > MAX_COLS || r.iter().any(|c| c.len() > 131072) {
                return err("IMPORT_COLUMN_LIMIT");
            }
            rows.push(Raw {
                row: if legacy_csv { i + 1 } else { physical },
                record: Some(i + 1),
                cells: r.iter().map(str::to_string).collect(),
                formula: HashSet::new(),
                numeric: HashSet::new(),
            });
            i += 1;
        }
        (rows, vec![], false, None)
    };
    let candidates=rows.iter().filter(|r|r.row<=50).map(|r|serde_json::json!({"row":r.row,"columns":r.cells.len(),"score":r.cells.iter().filter(|c|{let v=c.trim().to_lowercase(); ["compte","account","date","débit","debit","crédit","credit","libellé","montant","sens"].contains(&v.as_str())}).count()})).collect();
    let at = rows.iter().position(|r| r.row == fmt.header_row);
    let headers = if let Some(at) = at {
        let header = &rows[at];
        if header.cells.is_empty()
            || header.cells.iter().all(|x| x.trim().is_empty())
            || !header.formula.is_empty()
        {
            vec![]
        } else {
            let headers = header.cells.clone();
            rows.drain(..=at);
            headers
        }
    } else {
        vec![]
    };
    if rows.len() > MAX_ROWS {
        return err("IMPORT_ROW_LIMIT");
    }
    Ok(Parsed {
        candidates,
        headers,
        rows,
        sheets,
        kind: kind.into(),
        epoch1904: epoch,
        sheet_path,
    })
}
fn money(v: &str, sep: &str, group: &str, scale: u32, signed: bool) -> Result<i64> {
    let val = v.trim();
    if val.is_empty() {
        return Ok(0);
    }
    let (neg, val) = if let Some(x) = val.strip_prefix('-') {
        if !signed {
            return err("IMPORT_NEGATIVE");
        }
        (true, x)
    } else {
        (false, val)
    };
    let parts: Vec<_> = val.split(sep).collect();
    if parts.len() > 2 || parts[0].is_empty() {
        return err("IMPORT_AMOUNT");
    }
    let groups: Vec<_> = if group.is_empty() {
        vec![parts[0]]
    } else {
        parts[0].split(group).collect()
    };
    if groups.len() > 1
        && (groups[0].is_empty() || groups[0].len() > 3 || groups[1..].iter().any(|x| x.len() != 3))
    {
        return err("IMPORT_AMOUNT");
    }
    let whole = groups.concat();
    let original_frac = parts.get(1).copied().unwrap_or("");
    let frac = original_frac.trim_end_matches('0');
    if whole.is_empty()
        || !whole.bytes().all(|x| x.is_ascii_digit())
        || !frac.bytes().all(|x| x.is_ascii_digit())
        || parts.len() == 2 && original_frac.is_empty()
        || frac.len() > scale as usize
    {
        return err("IMPORT_AMOUNT_PRECISION");
    }
    let n = whole
        .parse::<i64>()
        .map_err(|_| "IMPORT_AMOUNT_OVERFLOW")?
        .checked_mul(10i64.pow(scale))
        .and_then(|n| {
            n.checked_add(if frac.is_empty() {
                0
            } else {
                frac.parse::<i64>()
                    .ok()?
                    .checked_mul(10i64.pow(scale - frac.len() as u32))?
            })
        })
        .ok_or("IMPORT_AMOUNT_OVERFLOW")?;
    if n > 999_999_999_999_999_999 {
        return err("IMPORT_AMOUNT_OVERFLOW");
    }
    Ok(if neg { -n } else { n })
}
fn excel_date(v: &str, epoch1904: bool) -> Result<String> {
    let n: i32 = v.parse().map_err(|_| "IMPORT_DATE")?;
    if n < 0 || n > 2_958_465 || (!epoch1904 && n == 60) {
        return err("IMPORT_DATE");
    }
    let mut days = if epoch1904 {
        n
    } else {
        n - 1 - if n > 60 { 1 } else { 0 }
    };
    if days < 0 {
        return err("IMPORT_DATE");
    }
    let mut y = if epoch1904 { 1904 } else { 1900 };
    loop {
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        let d = if leap { 366 } else { 365 };
        if days < d {
            break;
        }
        days -= d;
        y += 1;
        if y > 9999 {
            return err("IMPORT_DATE");
        }
    }
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let mut m = 1;
    for d in [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ] {
        if days < d {
            break;
        }
        days -= d;
        m += 1
    }
    date(&format!("{y:04}-{m:02}-{:02}", days + 1))
}
fn row_date(v: &str, fmt: &str, epoch: bool) -> Result<String> {
    let v = v.trim();
    match fmt {
        "iso" => date(v),
        "dmy" => {
            let s: Vec<_> = v.split('/').collect();
            if s.len() != 3 {
                return err("IMPORT_DATE");
            }
            date(&format!("{}-{}-{}", s[2], s[1], s[0]))
        }
        "excel" => excel_date(v, epoch),
        _ => err("IMPORT_DATE"),
    }
}
fn mapping(spec: &ImportSpec, width: usize) -> Result<Vec<usize>> {
    if ![0, 2, 3].contains(&spec.scale)
        || ![".", ","].contains(&spec.decimal_separator.as_str())
        || !["", " ", ".", ","].contains(&spec.group_separator.as_str())
        || spec.decimal_separator == spec.group_separator
        || !["iso", "dmy", "excel"].contains(&spec.date_format.as_str())
    {
        return err("IMPORT_RULES");
    }
    let mut cols = vec![spec.account, spec.date];
    if let Some(c) = spec.journal {
        cols.push(c)
    }
    if let Some(c) = spec.sequence_ref {
        cols.push(c)
    }
    if let Some(l) = spec.label {
        cols.push(l)
    }
    match spec.mode.as_str() {
        "dc" => {
            cols.push(spec.debit.ok_or("IMPORT_MAPPING")?);
            cols.push(spec.credit.ok_or("IMPORT_MAPPING")?);
            if spec.amount.is_some() || spec.direction.is_some() {
                return err("IMPORT_MAPPING");
            }
        }
        "signed" | "direction" => {
            cols.push(spec.amount.ok_or("IMPORT_MAPPING")?);
            if spec.mode == "direction" {
                cols.push(spec.direction.ok_or("IMPORT_MAPPING")?)
            } else if spec.direction.is_some() {
                return err("IMPORT_MAPPING");
            }
            if spec.debit.is_some() || spec.credit.is_some() {
                return err("IMPORT_MAPPING");
            }
        }
        _ => return err("IMPORT_MAPPING"),
    }
    let unique: HashSet<_> = cols.iter().copied().collect();
    if unique.len() != cols.len() || cols.iter().any(|&x| x >= width) {
        return err("IMPORT_MAPPING");
    }
    Ok(cols)
}
fn normalize(
    p: &Parsed,
    s: &ImportSpec,
    start: &str,
    end: &str,
) -> Result<(Vec<Entry>, serde_json::Value)> {
    if p.headers.is_empty() {
        return err("IMPORT_HEADER");
    }
    let cols = mapping(s, p.headers.len())?;
    if s.date_format == "excel" && p.kind != "xlsx" {
        return err("IMPORT_RULES");
    }
    let mut entries = Vec::new();
    let mut issues = Vec::new();
    let mut counts = BTreeMap::<String, usize>::new();
    let (mut debit, mut credit) = (0i128, 0i128);
    for r in &p.rows {
        crate::jobs::checkpoint(1)?;
        let outcome = (|| -> Result<Entry> {
            if r.cells.len() > p.headers.len()
                || p.kind == "csv" && r.cells.len() != p.headers.len()
            {
                return err("IMPORT_ROW_WIDTH");
            }
            if cols.iter().any(|c| r.formula.contains(c)) {
                return err("IMPORT_FORMULA_OR_CELL_TYPE");
            }
            if r.numeric.contains(&s.account) {
                return err("IMPORT_ACCOUNT_TEXT_REQUIRED");
            }
            let get = |c: usize| r.cells.get(c).map(String::as_str).unwrap_or("");
            let account = text(get(s.account), 80, true).map_err(|_| "IMPORT_ACCOUNT")?;
            if account.chars().any(char::is_control) {
                return err("IMPORT_ACCOUNT");
            }
            let d =
                row_date(get(s.date), &s.date_format, p.epoch1904).map_err(|_| "IMPORT_DATE")?;
            if d.as_str() < start || d.as_str() > end {
                return err("IMPORT_PERIOD");
            }
            let amount = |c: usize, signed: bool| {
                money(
                    get(c),
                    if r.numeric.contains(&c) {
                        "."
                    } else {
                        &s.decimal_separator
                    },
                    if r.numeric.contains(&c) {
                        ""
                    } else {
                        &s.group_separator
                    },
                    s.scale,
                    signed,
                )
            };
            let (dr, cr) = match s.mode.as_str() {
                "dc" => (
                    amount(s.debit.unwrap(), false)?,
                    amount(s.credit.unwrap(), false)?,
                ),
                "signed" => {
                    let n = amount(s.amount.unwrap(), true)?;
                    (n.max(0), (-n).max(0))
                }
                _ => {
                    let n = amount(s.amount.unwrap(), false)?;
                    match get(s.direction.unwrap())
                        .trim()
                        .to_uppercase()
                        .replace("E\u{301}", "É")
                        .as_str()
                    {
                        "D" | "DEBIT" | "DÉBIT" => (n, 0),
                        "C" | "CREDIT" | "CRÉDIT" => (0, n),
                        _ => return err("IMPORT_DIRECTION"),
                    }
                }
            };
            if dr > 0 && cr > 0 || dr == 0 && cr == 0 {
                return err("IMPORT_MOVEMENT");
            }
            let label = s
                .label
                .map(|i| text(get(i), 1000, false))
                .transpose()?
                .unwrap_or_default();
            let journal = s
                .journal
                .map(|i| text(get(i), 80, false))
                .transpose()?
                .unwrap_or_default();
            let sequence_ref = s
                .sequence_ref
                .map(|i| text(get(i), 80, false))
                .transpose()?
                .unwrap_or_default();
            debit += dr as i128;
            credit += cr as i128;
            Ok(Entry {
                source_row: r.row,
                source_record: r.record,
                account,
                date: d,
                label,
                journal,
                sequence_ref,
                debit_minor: dr.to_string(),
                credit_minor: cr.to_string(),
            })
        })();
        match outcome {
            Ok(e) => entries.push(e),
            Err(e) => {
                *counts.entry(e.clone()).or_default() += 1;
                if issues.len() < 100 {
                    issues.push(
                        serde_json::json!({"sourceRow":r.row,"sourceRecord":r.record,"code":e}),
                    )
                }
            }
        }
    }
    let valid = entries.len();
    let invalid = p.rows.len() - valid;
    let report = serde_json::json!({"ruleVersion":RULE,"records":p.rows.len(),"validRecords":valid,"invalidRecords":invalid,"issueCounts":counts,"issues":issues,"issuesTruncated":invalid>issues.len(),"debitMinor":debit.to_string(),"creditMinor":credit.to_string(),"differenceMinor":(debit-credit).to_string(),"scale":s.scale,"status":if invalid>0||valid==0||debit!=credit{"blocked"}else{"validated_unreconciled"},"preview":entries.iter().take(25).collect::<Vec<_>>(),"transformationJournal":[{"rule":"account","description":"Compte texte, espaces périphériques retirés"},{"rule":"date","description":s.date_format},{"rule":"amount","description":s.mode,"scale":s.scale,"decimalSeparator":s.decimal_separator,"groupSeparator":s.group_separator} ]});
    Ok((entries, report))
}
impl Repository {
    fn import_scope(&self, mission: &str, write: bool) -> Result<(String, String, String)> {
        self.member(mission)?;
        if write {
            self.write()?;
        }
        let (state,start,end,currency,pack):(String,String,String,String,String)=db(self.conn.query_row("SELECT state,period_start,period_end,currency,pack FROM mission WHERE firm_id=? AND id=?",params![self.firm_id,mission],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))))?;
        if state != "active" {
            return err("BUSINESS_MISSION_NOT_ACTIVE");
        }
        if pack != "syscohada" {
            return err("IMPORT_PACK_NOT_SUPPORTED");
        }
        Ok((start, end, currency))
    }
    pub fn inspect_import(
        &self,
        mission: &str,
        input: ImportSource,
        fmt: ImportFormat,
    ) -> Result<serde_json::Value> {
        self.import_scope(mission, true)?;
        let (name, bytes, kind) = source(input)?;
        let p = parse(&bytes, &kind, &fmt)?;
        Ok(
            serde_json::json!({"fileName":name,"sha256":hash(&bytes),"bytes":bytes.len(),"kind":kind,"headers":p.headers,"headerCandidates":p.candidates,"sheets":p.sheets,"records":p.rows.len(),"preview":p.rows.iter().take(12).map(|r|serde_json::json!({"sourceRow":r.row,"sourceRecord":r.record,"cells":r.cells})).collect::<Vec<_>>()}),
        )
    }
    pub fn analyze_import(
        &self,
        mission: &str,
        input: ImportSource,
        spec: ImportSpec,
    ) -> Result<serde_json::Value> {
        let (start, end, currency) = self.import_scope(mission, true)?;
        // OHADA currencies configured in M1 have no minor unit, except CDF (2).
        if spec.scale != if currency == "CDF" { 2 } else { 0 } {
            return err("IMPORT_CURRENCY_SCALE");
        }
        let (_, bytes, kind) = source(input)?;
        let p = parse(&bytes, &kind, &spec.format)?;
        let (_, mut report) = normalize(&p, &spec, &start, &end)?;
        report["sha256"] = serde_json::json!(hash(&bytes));
        report["currency"] = serde_json::json!(currency);
        Ok(report)
    }
    pub fn import_profiles(&self, mission: &str) -> Result<serde_json::Value> {
        self.import_scope(mission, true)?;
        let mut q=db(self.conn.prepare("SELECT id,name,kind,headers_json,spec_json FROM import_profile WHERE firm_id=? ORDER BY name LIMIT 200"))?;
        let rows = db(q.query_map([&self.firm_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        }))?;
        let mut out = vec![];
        for row in rows {
            let (id, name, kind, h, s) = db(row)?;
            out.push(serde_json::json!({"id":id,"name":name,"kind":kind,"headers":serde_json::from_str::<serde_json::Value>(&h).map_err(|_|"IMPORT_PROFILE_INVALID")?,"spec":serde_json::from_str::<ImportSpec>(&s).map_err(|_|"IMPORT_PROFILE_INVALID")?}))
        }
        Ok(serde_json::json!(out))
    }
    pub fn save_import_profile(
        &mut self,
        mission: &str,
        name: &str,
        input: ImportSource,
        spec: ImportSpec,
    ) -> Result<String> {
        let (start, end, currency) = self.import_scope(mission, true)?;
        if spec.scale != if currency == "CDF" { 2 } else { 0 } {
            return err("IMPORT_CURRENCY_SCALE");
        }
        let name = text(name, 100, true)?;
        let (_, bytes, kind) = source(input)?;
        let p = parse(&bytes, &kind, &spec.format)?;
        let (_, report) = normalize(&p, &spec, &start, &end)?;
        if report["status"] != "validated_unreconciled" {
            return err("IMPORT_BLOCKED");
        }
        let h = serde_json::to_string(&p.headers).map_err(|_| "IMPORT_SERIALIZE")?;
        let s = serde_json::to_string(&spec).map_err(|_| "IMPORT_SERIALIZE")?;
        let id = id();
        let tx = db(self.conn.transaction())?;
        let count: i64 = db(tx.query_row(
            "SELECT count(*) FROM import_profile WHERE firm_id=?",
            [&self.firm_id],
            |r| r.get(0),
        ))?;
        if count >= 200 {
            return err("IMPORT_PROFILE_LIMIT");
        }
        db(tx.execute(
            "INSERT INTO import_profile VALUES(?,?,?,?,?,?,?)",
            params![id, self.firm_id, name, kind, h, s, self.actor_id],
        ))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "import_profile_saved",
            &id,
        )?;
        crate::jobs::commit_barrier()?;
        db(tx.commit())?;
        Ok(id)
    }
    pub fn preview_import_balance(
        &self,
        mission: &str,
        input: ImportSource,
        spec: ImportSpec,
        reference: ImportSource,
        reference_spec: ReferenceSpec,
    ) -> Result<serde_json::Value> {
        let (start, end, currency) = self.import_scope(mission, true)?;
        if spec.scale != if currency == "CDF" { 2 } else { 0 } {
            return err("IMPORT_CURRENCY_SCALE");
        }
        let (_, bytes, kind) = source(input)?;
        let p = parse(&bytes, &kind, &spec.format)?;
        let (entries, report) = normalize(&p, &spec, &start, &end)?;
        if report["status"] != "validated_unreconciled" {
            return err("IMPORT_BLOCKED");
        }
        let b = analysis::prepare_balance(
            &entries,
            &bytes,
            &p,
            reference,
            reference_spec,
            spec.scale,
            &start,
            &end,
            &currency,
        )?;
        Ok(serde_json::json!({"result":b.result,"sourceSha":hash(&b.bytes),"glSha":hash(&bytes)}))
    }
    pub fn commit_import_reconciled(
        &mut self,
        mission: &str,
        input: ImportSource,
        spec: ImportSpec,
        expected_hash: &str,
        reason: &str,
        reference: ImportSource,
        reference_spec: ReferenceSpec,
        expected_reference_hash: &str,
    ) -> Result<String> {
        self.commit_import_inner(
            mission,
            input,
            spec,
            expected_hash,
            reason,
            Some((reference, reference_spec, expected_reference_hash)),
        )
    }
    pub fn commit_import(
        &mut self,
        mission: &str,
        input: ImportSource,
        spec: ImportSpec,
        expected_hash: &str,
        reason: &str,
    ) -> Result<String> {
        self.commit_import_inner(mission, input, spec, expected_hash, reason, None)
    }
    fn commit_import_inner(
        &mut self,
        mission: &str,
        input: ImportSource,
        spec: ImportSpec,
        expected_hash: &str,
        reason: &str,
        reference: Option<(ImportSource, ReferenceSpec, &str)>,
    ) -> Result<String> {
        let (start, end, currency) = self.import_scope(mission, true)?;
        if spec.scale != if currency == "CDF" { 2 } else { 0 } {
            return err("IMPORT_CURRENCY_SCALE");
        }
        let reason = text(reason, 1000, true)?;
        let (name, bytes, kind) = source(input)?;
        let sha = hash(&bytes);
        if sha != expected_hash {
            return err("IMPORT_SOURCE_CHANGED");
        }
        let p = parse(&bytes, &kind, &spec.format)?;
        let (entries, mut report) = normalize(&p, &spec, &start, &end)?;
        if report["status"] != "validated_unreconciled" {
            return err("IMPORT_BLOCKED");
        }
        let balance = if let Some((reference, rs, expected)) = reference {
            let b = analysis::prepare_balance(
                &entries, &bytes, &p, reference, rs, spec.scale, &start, &end, &currency,
            )?;
            if hash(&b.bytes) != expected {
                return err("IMPORT_SOURCE_CHANGED");
            }
            Some(b)
        } else {
            None
        };
        report["sha256"] = serde_json::json!(sha);
        report["currency"] = serde_json::json!(currency);
        report["headers"] = serde_json::json!(p.headers);
        let spec_json = serde_json::to_string(&spec).map_err(|_| "IMPORT_SERIALIZE")?;
        let report_json = serde_json::to_string(&report).map_err(|_| "IMPORT_SERIALIZE")?;
        let id = id();
        let tx = db(self.conn.transaction())?;
        let version:i64=db(tx.query_row("SELECT coalesce(max(version),0)+1 FROM import_dataset WHERE firm_id=? AND mission_id=?",params![self.firm_id,mission],|r|r.get(0)))?;
        if version > 100 {
            return err("IMPORT_DATASET_LIMIT");
        }
        db(tx.execute("INSERT INTO import_dataset(id,firm_id,mission_id,version,file_name,sha256,source,spec_json,report_json,row_count,debit_minor,credit_minor,scale,currency,reconciliation_reason,status,created_by) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,'unreconciled',?)",params![id,self.firm_id,mission,version,name,sha,bytes.as_slice(),spec_json,report_json,entries.len() as i64,report["debitMinor"].as_str().unwrap(),report["creditMinor"].as_str().unwrap(),spec.scale,currency,reason,self.actor_id]))?;
        {
            let mut insert = db(tx.prepare("INSERT INTO import_entry(firm_id,mission_id,dataset_id,source_row,account,entry_date,label,debit_minor,credit_minor,journal,sequence_ref,source_record) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)"))?;
            for e in entries {
                crate::jobs::checkpoint(1)?;
                db(insert.execute(params![
                    self.firm_id,
                    mission,
                    id,
                    e.source_row as i64,
                    e.account,
                    e.date,
                    e.label,
                    e.debit_minor
                        .parse::<i64>()
                        .map_err(|_| "IMPORT_AMOUNT_OVERFLOW")?,
                    e.credit_minor
                        .parse::<i64>()
                        .map_err(|_| "IMPORT_AMOUNT_OVERFLOW")?,
                    e.journal,
                    e.sequence_ref,
                    e.source_record.map(|v| v as i64)
                ]))?;
            }
        }
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "gl_dataset_committed",
            &id,
        )?;
        if let Some(b) = balance.as_ref() {
            analysis::insert_prepared_balance(&tx, &self.firm_id, &self.actor_id, mission, &id, b)?;
        }
        crate::jobs::commit_barrier()?;
        db(tx.commit())?;
        Ok(id)
    }
    pub fn import_datasets(&self, mission: &str) -> Result<serde_json::Value> {
        self.import_scope(mission, false)?;
        let mut q=db(self.conn.prepare("SELECT id,version,file_name,sha256,row_count,debit_minor,credit_minor,scale,currency,reconciliation_reason,status,created_at,source_chunked,json_extract(report_json,'$.ruleVersion') FROM import_dataset WHERE firm_id=? AND mission_id=? ORDER BY version DESC LIMIT 100"))?;
        let rows=db(q.query_map(params![self.firm_id,mission],|r|Ok(serde_json::json!({"id":r.get::<_,String>(0)?,"version":r.get::<_,i64>(1)?,"fileName":r.get::<_,String>(2)?,"sha256":r.get::<_,String>(3)?,"records":r.get::<_,i64>(4)?,"debitMinor":r.get::<_,String>(5)?,"creditMinor":r.get::<_,String>(6)?,"scale":r.get::<_,i64>(7)?,"currency":r.get::<_,String>(8)?,"reason":r.get::<_,String>(9)?,"status":r.get::<_,String>(10)?,"createdAt":r.get::<_,String>(11)?,"sourceChunked":r.get::<_,i64>(12)?!=0,"sourceRowKind":if r.get::<_,String>(2)?.to_lowercase().ends_with(".xlsx") {"physical"} else if r.get::<_,Option<String>>(13)?.as_deref()==Some(RULE) {"physical"} else {"legacy_record"}}))))?;
        Ok(serde_json::json!(db(
            rows.collect::<rusqlite::Result<Vec<_>>>()
        )?))
    }
    fn dataset_scope(&self, mission: &str, dataset: &str) -> Result<()> {
        self.import_scope(mission, false)?;
        let exists: bool = db(self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM import_dataset WHERE firm_id=? AND mission_id=? AND id=?)",
            params![self.firm_id, mission, dataset],
            |r| r.get(0),
        ))?;
        if !exists {
            return err("BUSINESS_ACCESS_DENIED");
        }
        Ok(())
    }
    /// Candidate read-only parity check on a bounded slice, not a full-dataset conclusion.
    pub fn polars_check(&self, mission: &str, dataset: &str, offset: usize) -> Result<serde_json::Value> {
        self.polars_check_with(mission, dataset, offset, crate::sidecar::aggregate)
    }
    // Private to the business crate; tests can exercise progress without an external executable.
    pub(crate) fn polars_check_with(
        &self, mission: &str, dataset: &str, offset: usize,
        aggregate: impl FnOnce(&[[String; 3]]) -> Result<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        self.dataset_scope(mission, dataset)?;
        if offset > 5_000_000 { return err("IMPORT_PAGE"); }
        let total: i64 = db(self.conn.query_row(
            "SELECT count(*) FROM import_entry WHERE firm_id=? AND mission_id=? AND dataset_id=?",
            params![self.firm_id, mission, dataset], |r| r.get(0)))?;
        let mut q = db(self.conn.prepare("SELECT account,debit_minor,credit_minor FROM import_entry WHERE firm_id=? AND mission_id=? AND dataset_id=? ORDER BY source_row LIMIT 20000 OFFSET ?"))?;
        let entries = db(q.query_map(params![self.firm_id, mission, dataset, offset as i64],
            |r| Ok((r.get::<_,String>(0)?, r.get::<_,i64>(1)?, r.get::<_,i64>(2)?))))?;
        let mut rows = Vec::new();
        let mut sums: BTreeMap<String,(usize,i128,i128)> = BTreeMap::new();
        for row in entries {
            let (account,d,c) = db(row)?;
            if d < 0 || c < 0 { return err("IMPORT_INTEGRITY"); }
            let sum = sums.entry(account.clone()).or_default();
            sum.0 += 1; sum.1 += i128::from(d); sum.2 += i128::from(c);
            rows.push([account,d.to_string(),c.to_string()]);
            if rows.len() % 1024 == 0 { crate::jobs::checkpoint(1024)?; }
        }
        crate::jobs::checkpoint((rows.len() % 1024) as u64)?;
        if rows.is_empty() { return err("IMPORT_PAGE"); }
        let expected = serde_json::json!({"rows":rows.len(),"accounts":sums.iter().map(|(a,(n,d,c))|
            serde_json::json!([a,n,d.to_string(),c.to_string()])).collect::<Vec<_>>()});
        let computed = aggregate(&rows)?;
        if computed != expected { return err("ENGINE_PARITY_MISMATCH"); }
        Ok(serde_json::json!({"matches":true,"offset":offset,"rows":rows.len(),"total":total,"accounts":sums.len()}))
    }
    pub fn import_page(
        &self,
        mission: &str,
        dataset: &str,
        account: &str,
        offset: usize,
        limit: usize,
    ) -> Result<serde_json::Value> {
        self.dataset_scope(mission, dataset)?;
        if limit == 0 || limit > 100 || offset > 5_000_000 {
            return err("IMPORT_PAGE");
        }
        let account = text(account, 80, false)?;
        let total:i64=db(self.conn.query_row("SELECT count(*) FROM import_entry WHERE firm_id=? AND mission_id=? AND dataset_id=? AND (?='' OR account=?)",params![self.firm_id,mission,dataset,account,account],|r|r.get(0)))?;
        let mut q=db(self.conn.prepare("SELECT source_row,account,entry_date,label,debit_minor,credit_minor,journal,sequence_ref,source_record FROM import_entry WHERE firm_id=? AND mission_id=? AND dataset_id=? AND (?='' OR account=?) ORDER BY source_row LIMIT ? OFFSET ?"))?;
        let rows = db(q.query_map(
            params![
                self.firm_id,
                mission,
                dataset,
                account,
                account,
                limit as i64,
                offset as i64
            ],
            |r| {
                Ok(Entry {
                    source_row: r.get::<_, i64>(0)? as usize,
                    source_record: r.get::<_, Option<i64>>(8)?.map(|v| v as usize),
                    account: r.get(1)?,
                    date: r.get(2)?,
                    label: r.get(3)?,
                    debit_minor: r.get::<_, i64>(4)?.to_string(),
                    credit_minor: r.get::<_, i64>(5)?.to_string(),
                    journal: r.get(6)?,
                    sequence_ref: r.get(7)?,
                })
            },
        ))?;
        Ok(
            serde_json::json!({"total":total,"rows":db(rows.collect::<rusqlite::Result<Vec<_>>>())?}),
        )
    }
    pub fn export_import_page(
        &mut self,
        mission: &str,
        dataset: &str,
        account: &str,
        after: i64,
    ) -> Result<serde_json::Value> {
        self.dataset_scope(mission, dataset)?;
        if after < 0 {
            return err("IMPORT_PAGE");
        }
        let account = text(account, 80, false)?;
        let (file,rule):(String,Option<String>)=db(self.conn.query_row("SELECT file_name,json_extract(report_json,'$.ruleVersion') FROM import_dataset WHERE firm_id=? AND mission_id=? AND id=?",params![self.firm_id,mission,dataset],|r|Ok((r.get(0)?,r.get(1)?))))?;
        let row_kind = if file.to_lowercase().ends_with(".xlsx") || rule.as_deref() == Some(RULE) {
            "physical"
        } else {
            "legacy_record"
        };
        let mut writer = csv::WriterBuilder::new()
            .delimiter(b';')
            .from_writer(Vec::new());
        if after == 0 {
            writer
                .write_record([
                    "source_row",
                    "compte",
                    "date",
                    "libelle",
                    "debit_minor",
                    "credit_minor",
                    "journal",
                    "reference",
                    "source_record",
                    "source_row_kind",
                ])
                .map_err(|_| "IMPORT_EXPORT")?;
        }
        let mut last = after;
        let mut count = 0;
        fn safe(s: String) -> String {
            if s.trim_start_matches(|c: char| c.is_whitespace() || c.is_control())
                .starts_with(['=', '+', '-', '@'])
                || s.starts_with(['\t', '\r', '\n'])
            {
                format!("'{s}")
            } else {
                s
            }
        }
        {
            let mut q=db(self.conn.prepare("SELECT source_row,account,entry_date,label,debit_minor,credit_minor,journal,sequence_ref,source_record FROM import_entry WHERE firm_id=? AND mission_id=? AND dataset_id=? AND source_row>? AND (?='' OR account=?) ORDER BY source_row LIMIT 5000"))?;
            let mut rs = db(q.query(params![
                self.firm_id,
                mission,
                dataset,
                after,
                account,
                account
            ]))?;
            while let Some(r) = db(rs.next())? {
                last = db(r.get(0))?;
                let fields = [
                    last.to_string(),
                    safe(db(r.get(1))?),
                    db(r.get(2))?,
                    safe(db(r.get(3))?),
                    db(r.get::<_, i64>(4))?.to_string(),
                    db(r.get::<_, i64>(5))?.to_string(),
                    safe(db(r.get(6))?),
                    safe(db(r.get(7))?),
                    db(r.get::<_, Option<i64>>(8))?
                        .map(|n| n.to_string())
                        .unwrap_or_default(),
                    row_kind.into(),
                ];
                writer.write_record(fields).map_err(|_| "IMPORT_EXPORT")?;
                count += 1;
            }
        }
        let bytes = writer.into_inner().map_err(|_| "IMPORT_EXPORT")?;
        if after == 0 {
            let tx = db(self.conn.transaction())?;
            Self::event(
                &tx,
                &self.firm_id,
                &self.actor_id,
                Some(mission),
                "gl_normalized_export_started",
                dataset,
            )?;
            db(tx.commit())?;
        }
        Ok(
            serde_json::json!({"contentBase64":STANDARD.encode(bytes),"next":last,"done":count<5000,"rows":count}),
        )
    }
    pub fn import_original(&mut self, mission: &str, dataset: &str) -> Result<serde_json::Value> {
        self.dataset_scope(mission, dataset)?;
        let(name,sha,bytes,chunked):(String,String,Vec<u8>,i64)=db(self.conn.query_row("SELECT file_name,sha256,source,source_chunked FROM import_dataset WHERE firm_id=? AND mission_id=? AND id=?",params![self.firm_id,mission,dataset],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))))?;
        if chunked != 0 {
            return err("IMPORT_CHUNKED_SOURCE");
        };
        let bytes = Zeroizing::new(bytes);
        if hash(&bytes) != sha {
            return err("IMPORT_INTEGRITY");
        }
        let tx = db(self.conn.transaction())?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "gl_original_read",
            dataset,
        )?;
        db(tx.commit())?;
        Ok(
            serde_json::json!({"fileName":name,"sha256":sha,"contentBase64":STANDARD.encode(&*bytes),"mime":"application/octet-stream"}),
        )
    }
}
