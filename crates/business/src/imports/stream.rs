//! Bounded CSV intake. Staging and originals are encrypted by the existing SQLCipher connection.
//! No renderer-provided filesystem path. A complete dataset is published only by a single transaction.
use super::*;
use serde_json::{json, Value};
const CHUNK: usize = 524288;
const MAX_STREAM_BYTES: usize = 512 * 1024 * 1024;
const MAX_STREAM_ROWS: usize = 5_000_000;
const BATCH: usize = 2048;
const MAX_RECORD: usize = 1024 * 1024;
struct Reader<'a> {
    conn: &'a Connection,
    firm: &'a str,
    mission: &'a str,
    stage: &'a str,
    next: usize,
    total: usize,
    buf: Zeroizing<Vec<u8>>,
    offset: usize,
    hash: sha2::Sha256,
    delim: u8,
    state: u8,
    record: usize,
    first: bool,
}
impl<'a> Reader<'a> {
    fn new(
        conn: &'a Connection,
        firm: &'a str,
        mission: &'a str,
        stage: &'a str,
        delim: u8,
    ) -> Self {
        Self {
            conn,
            firm,
            mission,
            stage,
            next: 0,
            total: 0,
            buf: Zeroizing::new(vec![]),
            offset: 0,
            hash: sha2::Sha256::new(),
            delim,
            state: 0,
            record: 0,
            first: true,
        }
    }
    fn verify_byte(&mut self, b: u8) -> std::io::Result<()> {
        self.record += 1;
        if self.record > MAX_RECORD {
            return Err(std::io::Error::other("record limit"));
        }
        self.state = match (self.state, b) {
            (0, b'"') => 2,
            (0, b'\r' | b'\n') => {
                self.record = 0;
                0
            }
            (0, c) if c == self.delim => 0,
            (0, _) => 1,
            (1, b'"') => return Err(std::io::Error::other("quote")),
            (1, b'\r' | b'\n') => {
                self.record = 0;
                0
            }
            (1, c) if c == self.delim => 0,
            (1, _) => 1,
            (2, b'"') => 3,
            (2, _) => 2,
            (3, b'"') => 2,
            (3, b'\r' | b'\n') => {
                self.record = 0;
                0
            }
            (3, c) if c == self.delim => 0,
            (3, _) => return Err(std::io::Error::other("quote")),
            _ => unreachable!(),
        };
        Ok(())
    }
}
impl Read for Reader<'_> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        if self.offset == self.buf.len() {
            crate::jobs::checkpoint(0).map_err(std::io::Error::other)?;
            let blob:Option<Vec<u8>>=self.conn.query_row("SELECT bytes FROM import_stage_chunk WHERE firm_id=? AND mission_id=? AND stage_id=? AND seq=?",params![self.firm,self.mission,self.stage,self.next as i64],|r|r.get(0)).optional().map_err(std::io::Error::other)?;
            let Some(blob) = blob else {
                if self.state == 2 {
                    return Err(std::io::Error::other("unterminated quote"));
                }
                return Ok(0);
            };
            self.total += blob.len();
            self.hash.update(&blob);
            self.buf = Zeroizing::new(blob);
            self.offset = 0;
            self.next += 1;
            // The renderer uploads fixed chunks except the last, so BOM cannot straddle chunks.
            if self.first {
                if self.buf.starts_with(b"\xef\xbb\xbf") {
                    self.offset = 3
                }
                self.first = false;
            }
            if self.offset == self.buf.len() {
                return self.read(out);
            }
        }
        let n = out.len().min(self.buf.len() - self.offset);
        for i in self.offset..self.offset + n {
            let b = self.buf[i];
            self.verify_byte(b)?
        }
        out[..n].copy_from_slice(&self.buf[self.offset..self.offset + n]);
        self.offset += n;
        Ok(n)
    }
}
fn delim(fmt: &ImportFormat) -> Result<u8> {
    if !(1..=50).contains(&fmt.header_row) {
        return err("IMPORT_HEADER");
    }
    match fmt.delimiter.as_str() {
        ";" => Ok(b';'),
        "," => Ok(b','),
        "\t" => Ok(b'\t'),
        "|" => Ok(b'|'),
        _ => err("IMPORT_DELIMITER"),
    }
}
fn cells(record: &csv::ByteRecord, fmt: &ImportFormat) -> Result<Vec<String>> {
    if record.len() > MAX_COLS || record.iter().any(|x| x.len() > 131072) {
        return err("IMPORT_COLUMN_LIMIT");
    }
    record
        .iter()
        .map(|bytes| match fmt.encoding.as_str() {
            "utf-8" => std::str::from_utf8(bytes)
                .map(str::to_owned)
                .map_err(|_| "IMPORT_ENCODING".into()),
            "cp1252" => {
                let (s, _, bad) = encoding_rs::WINDOWS_1252.decode(bytes);
                if bad {
                    err("IMPORT_ENCODING")
                } else {
                    Ok(s.into_owned())
                }
            }
            _ => err("IMPORT_ENCODING"),
        })
        .collect()
}
struct Scan {
    headers: Vec<String>,
    preview: Vec<Value>,
    candidates: Vec<Value>,
    records: usize,
    sha: String,
    report: Value,
}
fn scan(
    conn: &Connection,
    firm: &str,
    mission: &str,
    stage: &str,
    expected: usize,
    fmt: &ImportFormat,
    spec: Option<&ImportSpec>,
    start: &str,
    end: &str,
    mut consume: impl FnMut(Vec<Entry>) -> Result<()>,
) -> Result<Scan> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delim(fmt)?)
        .has_headers(false)
        .flexible(true)
        .from_reader(PhysicalCsv::new(Reader::new(
            conn,
            firm,
            mission,
            stage,
            delim(fmt)?,
        )));
    let mut record = csv::ByteRecord::new();
    let mut row = 0;
    let mut headers = vec![];
    let mut preview = vec![];
    let mut candidates = vec![];
    let mut batch = vec![];
    let (mut records, mut valid, mut invalid) = (0usize, 0usize, 0usize);
    let (mut debit, mut credit) = (0i128, 0i128);
    let mut counts = BTreeMap::<String, usize>::new();
    let mut issues = vec![];
    let mut entry_preview = vec![];
    let mut process = |headers: &Vec<String>, batch: &mut Vec<Raw>| -> Result<()> {
        if batch.is_empty() {
            return Ok(());
        }
        if let Some(s) = spec {
            let p = Parsed {
                headers: headers.clone(),
                rows: std::mem::take(batch),
                sheets: vec![],
                candidates: vec![],
                kind: "csv".into(),
                epoch1904: false,
                sheet_path: None,
            };
            let (entries, rep) = normalize(&p, s, start, end)?;
            valid += entries.len();
            invalid += p.rows.len() - entries.len();
            debit += rep["debitMinor"]
                .as_str()
                .ok_or("IMPORT_INTEGRITY")?
                .parse::<i128>()
                .map_err(|_| "IMPORT_INTEGRITY")?;
            credit += rep["creditMinor"]
                .as_str()
                .ok_or("IMPORT_INTEGRITY")?
                .parse::<i128>()
                .map_err(|_| "IMPORT_INTEGRITY")?;
            for (k, v) in rep["issueCounts"].as_object().ok_or("IMPORT_INTEGRITY")? {
                *counts.entry(k.clone()).or_default() += v.as_u64().unwrap_or(0) as usize
            }
            for i in rep["issues"].as_array().unwrap() {
                if issues.len() < 100 {
                    issues.push(i.clone())
                }
            }
            for e in entries
                .iter()
                .take(25usize.saturating_sub(entry_preview.len()))
            {
                entry_preview.push(json!(e))
            }
            consume(entries)?;
        } else {
            batch.clear()
        }
        Ok(())
    };
    let mut batch_bytes = 0usize;
    loop {
        let has = match reader.read_byte_record(&mut record) {
            Ok(v) => v,
            Err(_) => {
                crate::jobs::checkpoint(0)?;
                return err("IMPORT_STREAM_CSV_INVALID");
            }
        };
        if !has {
            break;
        }
        crate::jobs::checkpoint(1)?;
        row += 1;
        let physical = reader.get_mut().next_line()?;
        if records >= MAX_STREAM_ROWS && physical > fmt.header_row {
            return err("IMPORT_ROW_LIMIT");
        }
        let values = cells(&record, fmt)?;
        if physical <= 50 {
            candidates.push(json!({"row":physical,"columns":values.len(),"score":values.iter().filter(|s|["compte","account","date","débit","debit","crédit","credit","libellé","montant","sens"].contains(&s.trim().to_lowercase().as_str())).count()}))
        }
        if physical == fmt.header_row {
            if values.is_empty() || values.iter().all(|s| s.trim().is_empty()) {
                return err("IMPORT_HEADER");
            }
            headers = values;
            if let Some(s) = spec {
                mapping(s, headers.len())?;
            }
            continue;
        }
        if physical < fmt.header_row {
            continue;
        }
        records += 1;
        if preview.len() < 12 {
            preview.push(json!({"sourceRow":physical,"sourceRecord":row,"cells":values}))
        }
        if spec.is_some() {
            batch_bytes += values.iter().map(|v| v.len() + 24).sum::<usize>();
            batch.push(Raw {
                row: physical,
                record: Some(row),
                cells: values,
                formula: HashSet::new(),
                numeric: HashSet::new(),
            });
            if batch.len() >= BATCH || batch_bytes >= 4 * 1024 * 1024 {
                process(&headers, &mut batch)?;
                batch_bytes = 0;
            }
        }
    }
    process(&headers, &mut batch)?;
    drop(process);
    let read = reader.into_inner().inner;
    if read.total != expected || headers.is_empty() {
        return err("IMPORT_STAGE_INCOMPLETE");
    }
    let sha = hex::encode(read.hash.finalize());
    let report = json!({"ruleVersion":RULE,"records":records,"validRecords":valid,"invalidRecords":invalid,"issueCounts":counts,"issues":issues,"issuesTruncated":invalid>issues.len(),"debitMinor":debit.to_string(),"creditMinor":credit.to_string(),"differenceMinor":(debit-credit).to_string(),"scale":spec.map(|s|s.scale),"status":if invalid>0||valid==0||debit!=credit{"blocked"}else{"validated_unreconciled"},"preview":entry_preview,"transformationJournal":[{"rule":"stream","description":"CSV par lots bornés, mêmes règles de normalisation"}],"sha256":sha,"headers":headers});
    Ok(Scan {
        headers,
        preview,
        candidates,
        records,
        sha,
        report,
    })
}
impl Repository {
    fn stage_info(
        &self,
        mission: &str,
        stage: &str,
        complete: bool,
    ) -> Result<(String, usize, usize, usize)> {
        self.import_scope(mission, true)?;
        let row:(String,i64,i64,i64)=self.conn.query_row("SELECT file_name,expected_bytes,received_bytes,next_chunk FROM import_stage WHERE firm_id=? AND mission_id=? AND id=?",params![self.firm_id,mission,stage],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(|_|"IMPORT_STAGE_NOT_FOUND")?;
        if complete && row.1 != row.2 {
            return err("IMPORT_STAGE_INCOMPLETE");
        }
        Ok((row.0, row.1 as usize, row.2 as usize, row.3 as usize))
    }
    pub fn begin_stage(&mut self, mission: &str, file_name: &str, size: usize) -> Result<String> {
        self.import_scope(mission, true)?;
        let name = text(file_name, 180, true)?;
        if !name.to_ascii_lowercase().ends_with(".csv")
            || name
                .chars()
                .any(|c| c.is_control() || "/\\:*?<>|".contains(c))
            || size == 0
            || size > MAX_STREAM_BYTES
        {
            return err("IMPORT_SIZE");
        }
        let tx = db(self.conn.transaction())?;
        let count: i64 = db(tx.query_row(
            "SELECT count(*) FROM import_stage WHERE firm_id=?",
            [&self.firm_id],
            |r| r.get(0),
        ))?;
        if count >= 1 {
            return err("IMPORT_STAGE_BUSY");
        }
        let stage = id();
        db(tx.execute("INSERT INTO import_stage(firm_id,mission_id,id,file_name,expected_bytes) VALUES(?,?,?,?,?)",params![self.firm_id,mission,stage,name,size as i64]))?;
        db(tx.commit())?;
        Ok(stage)
    }
    pub fn stage_chunk(
        &mut self,
        mission: &str,
        stage: &str,
        seq: usize,
        encoded: String,
    ) -> Result<usize> {
        let (_, size, received, next) = self.stage_info(mission, stage, false)?;
        if seq != next || encoded.len() > (CHUNK + 2) / 3 * 4 {
            return err("IMPORT_STAGE_CHUNK");
        }
        let bytes = Zeroizing::new(STANDARD.decode(encoded).map_err(|_| "IMPORT_ENCODING")?);
        if bytes.len() != CHUNK.min(size.saturating_sub(received)) || bytes.is_empty() {
            return err("IMPORT_STAGE_CHUNK");
        }
        let tx = db(self.conn.transaction())?;
        db(tx.execute(
            "INSERT INTO import_stage_chunk VALUES(?,?,?,?,?)",
            params![self.firm_id, mission, stage, seq as i64, bytes.as_slice()],
        ))?;
        db(tx.execute("UPDATE import_stage SET received_bytes=received_bytes+?,next_chunk=next_chunk+1 WHERE firm_id=? AND mission_id=? AND id=?",params![bytes.len() as i64,self.firm_id,mission,stage]))?;
        db(tx.commit())?;
        Ok(received + bytes.len())
    }
    pub fn pending_stage(&self, mission: &str) -> Result<Value> {
        self.import_scope(mission, true)?;
        let pending:Option<(String,String,i64,i64)>=db(self.conn.query_row(
            "SELECT id,file_name,expected_bytes,received_bytes FROM import_stage WHERE firm_id=? AND mission_id=?",
            params![self.firm_id,mission],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional())?;
        Ok(pending.map(|(id,name,size,received)|json!({"id":id,"fileName":name,"size":size,"received":received})).unwrap_or(Value::Null))
    }
    pub fn discard_stage(&mut self, mission: &str, stage: &str) -> Result<()> {
        // Idempotent, scoped cleanup: a commit or earlier cleanup may already have consumed it.
        self.import_scope(mission, true)?;
        db(self.conn.execute(
            "DELETE FROM import_stage WHERE firm_id=? AND mission_id=? AND id=?",
            params![self.firm_id, mission, stage],
        ))?;
        Ok(())
    }
    pub fn inspect_stage(&self, mission: &str, stage: &str, fmt: ImportFormat) -> Result<Value> {
        let (name, size, _, _) = self.stage_info(mission, stage, true)?;
        let s = scan(
            &self.conn,
            &self.firm_id,
            mission,
            stage,
            size,
            &fmt,
            None,
            "",
            "",
            |_| Ok(()),
        )?;
        Ok(
            json!({"fileName":name,"sha256":s.sha,"bytes":size,"kind":"csv","headers":s.headers,"headerCandidates":s.candidates,"sheets":[],"records":s.records,"preview":s.preview}),
        )
    }
    pub fn analyze_stage(&self, mission: &str, stage: &str, spec: ImportSpec) -> Result<Value> {
        let (_, size, _, _) = self.stage_info(mission, stage, true)?;
        let (start, end, currency) = self.import_scope(mission, true)?;
        if spec.scale != if currency == "CDF" { 2 } else { 0 } {
            return err("IMPORT_CURRENCY_SCALE");
        }
        let mut s = scan(
            &self.conn,
            &self.firm_id,
            mission,
            stage,
            size,
            &spec.format,
            Some(&spec),
            &start,
            &end,
            |_| Ok(()),
        )?;
        s.report["currency"] = json!(currency);
        Ok(s.report)
    }
    pub fn save_stage_profile(
        &mut self,
        mission: &str,
        stage: &str,
        name: &str,
        spec: ImportSpec,
    ) -> Result<String> {
        let name = text(name, 100, true)?;
        let report = self.analyze_stage(mission, stage, spec.clone())?;
        if report["status"] != "validated_unreconciled" {
            return err("IMPORT_BLOCKED");
        }
        let h = serde_json::to_string(&report["headers"]).map_err(|_| "IMPORT_SERIALIZE")?;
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
            params![id, self.firm_id, name, "csv", h, s, self.actor_id],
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
    pub fn preview_stage_balance(
        &self,
        mission: &str,
        stage: &str,
        spec: ImportSpec,
        reference: ImportSource,
        reference_spec: ReferenceSpec,
        expected_hash: &str,
    ) -> Result<Value> {
        let (_, size, _, _) = self.stage_info(mission, stage, true)?;
        let (start, end, currency) = self.import_scope(mission, true)?;
        if spec.scale != if currency == "CDF" { 2 } else { 0 } {
            return err("IMPORT_CURRENCY_SCALE");
        }
        let mut acc = analysis::BalanceAccumulator::new(expected_hash);
        let s = scan(
            &self.conn,
            &self.firm_id,
            mission,
            stage,
            size,
            &spec.format,
            Some(&spec),
            &start,
            &end,
            |entries| {
                for e in &entries {
                    acc.push(e)?
                }
                Ok(())
            },
        )?;
        if s.sha != expected_hash {
            return err("IMPORT_SOURCE_CHANGED");
        }
        if s.report["status"] != "validated_unreconciled" {
            return err("IMPORT_BLOCKED");
        }
        let b = acc.finish(
            &s.sha,
            reference,
            reference_spec,
            spec.scale,
            &start,
            &end,
            &currency,
        )?;
        Ok(json!({"result":b.result,"sourceSha":hash(&b.bytes),"glSha":s.sha}))
    }
    pub fn commit_stage(
        &mut self,
        mission: &str,
        stage: &str,
        spec: ImportSpec,
        expected_hash: &str,
        reason: &str,
    ) -> Result<String> {
        self.commit_stage_inner(mission, stage, spec, expected_hash, reason, None)
    }
    pub fn commit_stage_reconciled(
        &mut self,
        mission: &str,
        stage: &str,
        spec: ImportSpec,
        expected_hash: &str,
        reason: &str,
        reference: ImportSource,
        reference_spec: ReferenceSpec,
        expected_reference_hash: &str,
    ) -> Result<String> {
        self.commit_stage_inner(
            mission,
            stage,
            spec,
            expected_hash,
            reason,
            Some((reference, reference_spec, expected_reference_hash)),
        )
    }
    fn commit_stage_inner(
        &mut self,
        mission: &str,
        stage: &str,
        spec: ImportSpec,
        expected_hash: &str,
        reason: &str,
        reference: Option<(ImportSource, ReferenceSpec, &str)>,
    ) -> Result<String> {
        let (name, size, _, _) = self.stage_info(mission, stage, true)?;
        let (start, end, currency) = self.import_scope(mission, true)?;
        if spec.scale != if currency == "CDF" { 2 } else { 0 } {
            return err("IMPORT_CURRENCY_SCALE");
        }
        let reason = text(reason, 1000, true)?;
        let mut first = scan(
            &self.conn,
            &self.firm_id,
            mission,
            stage,
            size,
            &spec.format,
            Some(&spec),
            &start,
            &end,
            |_| Ok(()),
        )?;
        if first.sha != expected_hash {
            return err("IMPORT_SOURCE_CHANGED");
        }
        if first.report["status"] != "validated_unreconciled" {
            return err("IMPORT_BLOCKED");
        }
        first.report["currency"] = json!(currency);
        let spec_json = serde_json::to_string(&spec).map_err(|_| "IMPORT_SERIALIZE")?;
        let report_json = serde_json::to_string(&first.report).map_err(|_| "IMPORT_SERIALIZE")?;
        let dataset = id();
        let tx = db(self.conn.transaction())?;
        let version:i64=db(tx.query_row("SELECT coalesce(max(version),0)+1 FROM import_dataset WHERE firm_id=? AND mission_id=?",params![self.firm_id,mission],|r|r.get(0)))?;
        if version > 100 {
            return err("IMPORT_DATASET_LIMIT");
        }
        db(tx.execute("INSERT INTO import_dataset(id,firm_id,mission_id,version,file_name,sha256,source,spec_json,report_json,row_count,debit_minor,credit_minor,scale,currency,reconciliation_reason,status,created_by,source_chunked) VALUES(?,?,?,?,?,?,x'00',?,?,?,?,?,?,?,?,'unreconciled',?,1)",params![dataset,self.firm_id,mission,version,name,first.sha,spec_json,report_json,first.records as i64,first.report["debitMinor"].as_str().unwrap(),first.report["creditMinor"].as_str().unwrap(),spec.scale,currency,reason,self.actor_id]))?;
        let mut acc = reference
            .as_ref()
            .map(|_| analysis::BalanceAccumulator::new(&first.sha));
        {
            let mut insert=db(tx.prepare("INSERT INTO import_entry(firm_id,mission_id,dataset_id,source_row,account,entry_date,label,debit_minor,credit_minor,journal,sequence_ref,source_record) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)"))?;
            let second = scan(
                &tx,
                &self.firm_id,
                mission,
                stage,
                size,
                &spec.format,
                Some(&spec),
                &start,
                &end,
                |entries| {
                    for e in entries {
                        crate::jobs::checkpoint(1)?;
                        if let Some(a) = acc.as_mut() {
                            a.push(&e)?
                        }
                        db(insert.execute(params![
                            self.firm_id,
                            mission,
                            dataset,
                            e.source_row as i64,
                            e.account,
                            e.date,
                            e.label,
                            e.debit_minor
                                .parse::<i64>()
                                .map_err(|_| "IMPORT_INTEGRITY")?,
                            e.credit_minor
                                .parse::<i64>()
                                .map_err(|_| "IMPORT_INTEGRITY")?,
                            e.journal,
                            e.sequence_ref,
                            e.source_record.map(|v| v as i64)
                        ]))?;
                    }
                    Ok(())
                },
            )?;
            if second.sha != first.sha
                || second.report["status"] != "validated_unreconciled"
                || second.records != first.records
            {
                return err("IMPORT_INTEGRITY");
            }
        }
        if let Some((reference, rs, expected)) = reference {
            let b = acc.ok_or("IMPORT_INTEGRITY")?.finish(
                &first.sha, reference, rs, spec.scale, &start, &end, &currency,
            )?;
            if hash(&b.bytes) != expected {
                return err("IMPORT_SOURCE_CHANGED");
            }
            analysis::insert_prepared_balance(
                &tx,
                &self.firm_id,
                &self.actor_id,
                mission,
                &dataset,
                &b,
            )?;
        }
        db(tx.execute("INSERT INTO import_source_chunk SELECT firm_id,mission_id,?,seq,bytes FROM import_stage_chunk WHERE firm_id=? AND mission_id=? AND stage_id=?",params![dataset,self.firm_id,mission,stage]))?;
        db(tx.execute(
            "DELETE FROM import_stage WHERE firm_id=? AND mission_id=? AND id=?",
            params![self.firm_id, mission, stage],
        ))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "gl_dataset_committed",
            &dataset,
        )?;
        crate::jobs::commit_barrier()?;
        db(tx.commit())?;
        Ok(dataset)
    }
    pub fn source_chunk_info(&mut self, mission: &str, dataset: &str) -> Result<Value> {
        self.dataset_scope(mission, dataset)?;
        let(name,sha,chunked):(String,String,i64)=db(self.conn.query_row("SELECT file_name,sha256,source_chunked FROM import_dataset WHERE firm_id=? AND mission_id=? AND id=?",params![self.firm_id,mission,dataset],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))))?;
        if chunked != 1 {
            return err("IMPORT_CHUNKED_SOURCE");
        }
        let mut h = sha2::Sha256::new();
        let mut total = 0;
        let mut seq = 0i64;
        {
            let mut q=db(self.conn.prepare("SELECT seq,bytes FROM import_source_chunk WHERE firm_id=? AND mission_id=? AND dataset_id=? ORDER BY seq"))?;
            let mut rs = db(q.query(params![self.firm_id, mission, dataset]))?;
            while let Some(r) = db(rs.next())? {
                if db(r.get::<_, i64>(0))? != seq {
                    return err("IMPORT_INTEGRITY");
                }
                let b = Zeroizing::new(db(r.get::<_, Vec<u8>>(1))?);
                total += b.len();
                h.update(&*b);
                seq += 1;
            }
        }
        if hex::encode(h.finalize()) != sha || seq == 0 {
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
        Ok(json!({"fileName":name,"sha256":sha,"bytes":total,"chunks":seq}))
    }
    pub fn read_source_chunk(&mut self, mission: &str, dataset: &str, seq: usize) -> Result<Value> {
        self.dataset_scope(mission, dataset)?;
        let b=Zeroizing::new(self.conn.query_row("SELECT bytes FROM import_source_chunk WHERE firm_id=? AND mission_id=? AND dataset_id=? AND seq=?",params![self.firm_id,mission,dataset,seq as i64],|r|r.get::<_,Vec<u8>>(0)).map_err(|_|"IMPORT_STAGE_CHUNK")?);
        let tx = db(self.conn.transaction())?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "gl_original_chunk_read",
            dataset,
        )?;
        db(tx.commit())?;
        Ok(json!({"contentBase64":STANDARD.encode(&*b)}))
    }
}
