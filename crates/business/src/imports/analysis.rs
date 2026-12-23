//! M3.5/6: immutable, reproducible reference comparisons and audit indicators.
use super::*;
use serde_json::{json, Value};
const ANALYSIS_RULE: &str = "m3-analysis-v3";
const LEGACY_RULE: &str = "m3-analysis-v2";
const MAX_BANK: usize = 5000;
const MAX_FINDINGS: usize = 20_000;
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReferenceSpec {
    pub format: ImportFormat,
    pub kind: String,
    pub account: Option<usize>,
    pub date: Option<usize>,
    pub debit: Option<usize>,
    pub credit: Option<usize>,
    pub amount: Option<usize>,
    pub opening: Option<usize>,
    pub closing: Option<usize>,
    pub label: Option<usize>,
    pub decimal_separator: String,
    pub group_separator: String,
    pub date_format: String,
    pub currency: String,
    pub period_start: String,
    pub period_end: String,
    pub comparable_scope: String,
    pub bank_account: String,
    pub bank_sign: String,
    pub days: u32,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AnalyticsSpec {
    pub cutoff_days: u32,
    pub near_days: u32,
    pub account: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BankRow {
    source_row: i64,
    date: String,
    label: String,
    amount_minor: String,
}
#[derive(Clone)]
struct Gl {
    row: i64,
    account: String,
    date: String,
    label: String,
    debit: i64,
    credit: i64,
    journal: String,
    sequence: String,
}
fn hash_json(value: &Value) -> Result<String> {
    Ok(hash(
        &serde_json::to_vec(value).map_err(|_| "ANALYSIS_SERIALIZE")?,
    ))
}
fn json_str<T: Serialize>(v: &T) -> Result<String> {
    serde_json::to_string(v).map_err(|_| "ANALYSIS_SERIALIZE".into())
}
fn ordinal(s: &str) -> Result<i64> {
    date(s)?;
    let y: i64 = s[..4].parse().unwrap();
    let m: usize = s[5..7].parse().unwrap();
    let d: i64 = s[8..].parse().unwrap();
    let p = y - 1;
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    Ok(p * 365 + p / 4 - p / 100
        + p / 400
        + [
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
        ][..m - 1]
            .iter()
            .sum::<i64>()
        + d)
}
fn compatible_cols(p: &Parsed, indices: &[usize]) -> Result<()> {
    if p.headers.is_empty() {
        return err("IMPORT_HEADER");
    }
    if indices.iter().any(|&i| i >= p.headers.len())
        || indices.iter().copied().collect::<HashSet<_>>().len() != indices.len()
    {
        return err("IMPORT_MAPPING");
    }
    Ok(())
}
fn row_check(p: &Parsed, r: &Raw, indices: &[usize]) -> Result<()> {
    if r.cells.len() > p.headers.len() || p.kind == "csv" && r.cells.len() != p.headers.len() {
        return err("IMPORT_ROW_WIDTH");
    }
    if indices.iter().any(|c| r.formula.contains(c)) {
        return err("IMPORT_FORMULA_OR_CELL_TYPE");
    }
    Ok(())
}
fn cell(r: &Raw, c: usize) -> &str {
    r.cells.get(c).map(String::as_str).unwrap_or("")
}
fn ref_money(r: &Raw, c: usize, s: &ReferenceSpec, scale: u32, signed: bool) -> Result<i64> {
    money(
        cell(r, c),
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
        scale,
        signed,
    )
}
fn required(v: Option<usize>) -> Result<usize> {
    v.ok_or("IMPORT_MAPPING".into())
}
fn validate_ref(s: &ReferenceSpec, start: &str, end: &str, currency: &str) -> Result<()> {
    if s.currency != currency
        || s.period_start != start
        || s.period_end != end
        || s.comparable_scope.trim().is_empty()
    {
        return err("RECON_SCOPE");
    }
    text(&s.comparable_scope, 1000, true)?;
    if ![".", ","].contains(&s.decimal_separator.as_str())
        || !["", " ", ".", ","].contains(&s.group_separator.as_str())
        || s.group_separator == s.decimal_separator
        || !["iso", "dmy", "excel"].contains(&s.date_format.as_str())
        || s.days > 31
    {
        return err("IMPORT_RULES");
    }
    Ok(())
}
type Totals = BTreeMap<String, (i128, i128)>;
fn add_total(t: &mut Totals, account: &str, d: i64, c: i64) -> Result<()> {
    let q = t.entry(account.to_owned()).or_default();
    q.0 += d as i128;
    q.1 += c as i128;
    if t.len() > 100_000 {
        return err("RECON_ACCOUNT_LIMIT");
    }
    Ok(())
}
fn balance_report(gl: &[Gl], p: &Parsed, s: &ReferenceSpec, scale: u32) -> Result<Value> {
    let mut totals = Totals::new();
    for g in gl {
        add_total(&mut totals, &g.account, g.debit, g.credit)?;
    }
    balance_from_totals(&totals, p, s, scale)
}
fn balance_from_totals(glm: &Totals, p: &Parsed, s: &ReferenceSpec, scale: u32) -> Result<Value> {
    let a = required(s.account)?;
    let d = required(s.debit)?;
    let c = required(s.credit)?;
    let mut cols = vec![a, d, c];
    if s.opening.is_some() != s.closing.is_some() {
        return err("RECON_OPEN_CLOSE");
    }
    if let (Some(o), Some(k)) = (s.opening, s.closing) {
        cols.extend([o, k])
    }
    compatible_cols(p, &cols)?;
    let mut refmap = BTreeMap::new();
    for r in &p.rows {
        crate::jobs::checkpoint(1)?;
        row_check(p, r, &cols)?;
        if r.numeric.contains(&a) {
            return err("IMPORT_ACCOUNT_TEXT_REQUIRED");
        }
        let account = text(cell(r, a), 80, true)?;
        let debit = ref_money(r, d, s, scale, false)? as i128;
        let credit = ref_money(r, c, s, scale, false)? as i128;
        let opening = s
            .opening
            .filter(|&i| !cell(r, i).trim().is_empty())
            .map(|i| ref_money(r, i, s, scale, true))
            .transpose()?
            .map(i128::from);
        let closing = s
            .closing
            .filter(|&i| !cell(r, i).trim().is_empty())
            .map(|i| ref_money(r, i, s, scale, true))
            .transpose()?
            .map(i128::from);
        if refmap
            .insert(account, (r.row, debit, credit, opening, closing))
            .is_some()
        {
            return err("RECON_DUPLICATE_ACCOUNT");
        }
    }
    if refmap.is_empty() {
        return err("RECON_EMPTY");
    }
    let accounts: std::collections::BTreeSet<_> =
        glm.keys().chain(refmap.keys()).cloned().collect();
    let mut rows = vec![];
    let mut discrepancies = 0;
    let mut missing_saldos = 0;
    for account in accounts {
        let g = glm.get(&account);
        let b = refmap.get(&account);
        let (gd, gc) = g.copied().unwrap_or_default();
        let (bd, bc) = b.map(|x| (x.1, x.2)).unwrap_or_default();
        let bridge = b.and_then(|x| Some(x.3? + x.1 - x.2 - x.4?));
        let missing_saldo = s.opening.is_some() && b.is_some() && bridge.is_none();
        if missing_saldo {
            missing_saldos += 1;
        }
        let equal = g.is_some()
            && b.is_some()
            && gd == bd
            && gc == bc
            && !missing_saldo
            && bridge.unwrap_or(0) == 0;
        if !equal {
            discrepancies += 1
        }
        rows.push(json!({"account":account,"sourceRow":b.map(|x|x.0),"glDebit":gd.to_string(),"glCredit":gc.to_string(),"balanceDebit":bd.to_string(),"balanceCredit":bc.to_string(),"debitDifference":(gd-bd).to_string(),"creditDifference":(gc-bc).to_string(),"netDifference":(gd-gc-bd+bc).to_string(),"opening":b.and_then(|x|x.3).map(|v|v.to_string()),"closing":b.and_then(|x|x.4).map(|v|v.to_string()),"bridgeDifference":bridge.map(|v|v.to_string()),"status":if g.is_none(){"missing_gl"}else if b.is_none(){"missing_balance"}else if missing_saldo{"missing_open_close"}else if equal{"equal"}else{"difference"}}));
    }
    Ok(
        json!({"kind":"balance","status":if discrepancies==0{"movement_equal"}else{"differences"},"accounts":rows.len(),"differences":discrepancies,"rows":rows,"openingClosingChecked":s.opening.is_some()&&missing_saldos==0,"missingOpeningClosing":missing_saldos,"interpretation":"Comparaison des mouvements D/C. Le pont ouverture + mouvements = clôture contrôle uniquement la balance indépendante."}),
    )
}
fn bank_report(gl: &[Gl], p: &Parsed, s: &ReferenceSpec, scale: u32) -> Result<Value> {
    let d = required(s.date)?;
    let a = required(s.amount)?;
    let mut cols = vec![d, a];
    if let Some(l) = s.label {
        cols.push(l)
    }
    compatible_cols(p, &cols)?;
    let account = text(&s.bank_account, 80, true)?;
    if !["positive_inflow", "positive_outflow"].contains(&s.bank_sign.as_str()) {
        return err("RECON_BANK_SIGN");
    }
    let gl: Vec<_> = gl.iter().filter(|g| g.account == account).collect();
    if gl.is_empty() || gl.len() > MAX_BANK || p.rows.is_empty() || p.rows.len() > MAX_BANK {
        return err("RECON_BANK_LIMIT");
    }
    let mut bank = vec![];
    let mut by_amount = BTreeMap::<i64, Vec<(i64, i64)>>::new();
    let mut grows = vec![];
    for g in gl {
        crate::jobs::checkpoint(1)?;
        let amount = g.debit - g.credit;
        by_amount
            .entry(amount)
            .or_default()
            .push((g.row, ordinal(&g.date)?));
        grows.push(BankRow {
            source_row: g.row,
            date: g.date.clone(),
            label: g.label.clone(),
            amount_minor: amount.to_string(),
        })
    }
    let mut candidates = vec![];
    let mut candidate_count = 0u64;
    for r in &p.rows {
        crate::jobs::checkpoint(1)?;
        row_check(p, r, &cols)?;
        let day = row_date(cell(r, d), &s.date_format, p.epoch1904)?;
        if day < s.period_start || day > s.period_end {
            return err("IMPORT_PERIOD");
        }
        let amount = ref_money(r, a, s, scale, true)?
            * if s.bank_sign == "positive_outflow" {
                -1
            } else {
                1
            };
        if amount == 0 {
            return err("IMPORT_MOVEMENT");
        }
        let stamp = ordinal(&day)?;
        let label = s
            .label
            .map(|i| text(cell(r, i), 1000, false))
            .transpose()?
            .unwrap_or_default();
        for &(row, gday) in by_amount.get(&amount).into_iter().flatten() {
            if (stamp - gday).abs() <= s.days as i64 {
                candidate_count += 1;
                if candidates.len() < MAX_FINDINGS {
                    candidates.push(json!({"glRow":row,"bankRow":r.row,"amountMinor":amount.to_string(),"days":(stamp-gday).abs()}))
                }
            }
        }
        bank.push(BankRow {
            source_row: r.row as i64,
            date: day,
            label,
            amount_minor: amount.to_string(),
        });
    }
    Ok(
        json!({"kind":"bank","status":"candidates_only","glRows":grows,"bankRows":bank,"candidates":candidates,"candidateCount":candidate_count,"candidateTruncated":candidate_count>MAX_FINDINGS as u64,"interpretation":"Candidats non confirmés. Appariement explicite, montants nets sens compte GL, fenêtre en jours."}),
    )
}
fn update_hash(h: &mut sha2::Sha256, g: &Gl) -> Result<()> {
    h.update(
        json_str(&(
            &g.row,
            &g.account,
            &g.date,
            &g.label,
            g.debit,
            g.credit,
            &g.journal,
            &g.sequence,
        ))?
        .as_bytes(),
    );
    h.update(b"\n");
    Ok(())
}
fn population_hash(sha: &str, gl: &[Gl]) -> Result<String> {
    let mut h = sha2::Sha256::new();
    h.update(sha.as_bytes());
    for g in gl {
        crate::jobs::checkpoint(1)?;
        update_hash(&mut h, g)?;
    }
    Ok(hex::encode(h.finalize()))
}
pub(super) struct BalanceAccumulator {
    hash: sha2::Sha256,
    totals: Totals,
}
impl BalanceAccumulator {
    pub(super) fn new(sha: &str) -> Self {
        let mut hash = sha2::Sha256::new();
        hash.update(sha.as_bytes());
        Self {
            hash,
            totals: Totals::new(),
        }
    }
    pub(super) fn push(&mut self, e: &Entry) -> Result<()> {
        let g = Gl {
            row: e.source_row as i64,
            account: e.account.clone(),
            date: e.date.clone(),
            label: e.label.clone(),
            debit: e.debit_minor.parse().map_err(|_| "IMPORT_INTEGRITY")?,
            credit: e.credit_minor.parse().map_err(|_| "IMPORT_INTEGRITY")?,
            journal: e.journal.clone(),
            sequence: e.sequence_ref.clone(),
        };
        update_hash(&mut self.hash, &g)?;
        add_total(&mut self.totals, &g.account, g.debit, g.credit)
    }
    pub(super) fn finish(
        self,
        gl_sha: &str,
        input: ImportSource,
        spec: ReferenceSpec,
        scale: u32,
        start: &str,
        end: &str,
        currency: &str,
    ) -> Result<PreparedBalance> {
        validate_ref(&spec, start, end, currency)?;
        if spec.kind != "balance" {
            return err("RECON_KIND");
        }
        let (name, bytes, kind) = source(input)?;
        if hash(&bytes) == gl_sha {
            return err("RECON_CIRCULAR_SOURCE");
        }
        let parsed = parse(&bytes, &kind, &spec.format)?;
        let result = balance_from_totals(&self.totals, &parsed, &spec, scale)?;
        Ok(PreparedBalance {
            parameters: json!(spec),
            result,
            name,
            bytes,
            population: hex::encode(self.hash.finalize()),
        })
    }
}
pub(super) struct PreparedBalance {
    pub parameters: Value,
    pub result: Value,
    pub name: String,
    pub bytes: Zeroizing<Vec<u8>>,
    pub population: String,
}
pub(super) fn prepare_balance(
    entries: &[Entry],
    gl_source: &[u8],
    gl_parsed: &Parsed,
    input: ImportSource,
    spec: ReferenceSpec,
    scale: u32,
    start: &str,
    end: &str,
    currency: &str,
) -> Result<PreparedBalance> {
    validate_ref(&spec, start, end, currency)?;
    if spec.kind != "balance" {
        return err("RECON_KIND");
    }
    let (name, bytes, kind) = source(input)?;
    let p = parse(&bytes, &kind, &spec.format)?;
    if hash(&bytes) == hash(gl_source) && (kind != "xlsx" || p.sheet_path == gl_parsed.sheet_path) {
        return err("RECON_CIRCULAR_SOURCE");
    }
    let gl = entries
        .iter()
        .map(|e| {
            Ok(Gl {
                row: e.source_row as i64,
                account: e.account.clone(),
                date: e.date.clone(),
                label: e.label.clone(),
                debit: e.debit_minor.parse().map_err(|_| "IMPORT_INTEGRITY")?,
                credit: e.credit_minor.parse().map_err(|_| "IMPORT_INTEGRITY")?,
                journal: e.journal.clone(),
                sequence: e.sequence_ref.clone(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let result = balance_report(&gl, &p, &spec, scale)?;
    let population = population_hash(&hash(gl_source), &gl)?;
    Ok(PreparedBalance {
        parameters: json!(spec),
        result,
        name,
        bytes,
        population,
    })
}
pub(super) fn insert_prepared_balance(
    tx: &rusqlite::Transaction<'_>,
    firm: &str,
    actor: &str,
    mission: &str,
    dataset: &str,
    b: &PreparedBalance,
) -> Result<()> {
    let run = id();
    db(tx.execute("INSERT INTO data_run(id,firm_id,mission_id,dataset_id,kind,rule_version,population_sha,parameters,source_name,source_sha,source,result_json,result_sha,created_by) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)",params![run,firm,mission,dataset,"balance",ANALYSIS_RULE,b.population,json_str(&b.parameters)?,b.name,hash(&b.bytes),b.bytes.as_slice(),json_str(&b.result)?,hash_json(&b.result)?,actor]))?;
    Repository::event(tx, firm, actor, Some(mission), "data_run_created", &run)?;
    Ok(())
}
// All results are stored with rule version, exact parameters, source + population hashes.
impl Repository {
    fn population(
        &self,
        mission: &str,
        dataset: &str,
        account: &str,
    ) -> Result<(String, u32, Vec<Gl>)> {
        self.dataset_scope(mission, dataset)?;
        let(sha,scale,count):(String,u32,i64)=db(self.conn.query_row("SELECT sha256,scale,row_count FROM import_dataset WHERE firm_id=? AND mission_id=? AND id=?",params![self.firm_id,mission,dataset],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))))?;
        let mut q=db(self.conn.prepare("SELECT source_row,account,entry_date,label,debit_minor,credit_minor,journal,sequence_ref FROM import_entry WHERE firm_id=? AND mission_id=? AND dataset_id=? ORDER BY source_row"))?;
        let rows = db(q.query_map(params![self.firm_id, mission, dataset], |r| {
            Ok(Gl {
                row: r.get(0)?,
                account: r.get(1)?,
                date: r.get(2)?,
                label: r.get(3)?,
                debit: r.get(4)?,
                credit: r.get(5)?,
                journal: r.get(6)?,
                sequence: r.get(7)?,
            })
        }))?;
        let mut gl = vec![];
        let mut h = sha2::Sha256::new();
        h.update(sha.as_bytes());
        let mut read = 0i64;
        for g in rows {
            crate::jobs::checkpoint(1)?;
            let g = db(g)?;
            update_hash(&mut h, &g)?;
            read += 1;
            if g.account == account {
                if gl.len() >= MAX_BANK {
                    return err("RECON_BANK_LIMIT");
                }
                gl.push(g);
            }
        }
        if read != count {
            return err("ANALYSIS_POPULATION_INTEGRITY");
        }
        Ok((hex::encode(h.finalize()), scale, gl))
    }
    fn balance_population(&self, mission: &str, dataset: &str) -> Result<(String, u32, Totals)> {
        self.dataset_scope(mission, dataset)?;
        let(sha,scale,count):(String,u32,i64)=db(self.conn.query_row("SELECT sha256,scale,row_count FROM import_dataset WHERE firm_id=? AND mission_id=? AND id=?",params![self.firm_id,mission,dataset],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))))?;
        let mut q=db(self.conn.prepare("SELECT source_row,account,entry_date,label,debit_minor,credit_minor,journal,sequence_ref FROM import_entry WHERE firm_id=? AND mission_id=? AND dataset_id=? ORDER BY source_row"))?;
        let rows = db(q.query_map(params![self.firm_id, mission, dataset], |r| {
            Ok(Gl {
                row: r.get(0)?,
                account: r.get(1)?,
                date: r.get(2)?,
                label: r.get(3)?,
                debit: r.get(4)?,
                credit: r.get(5)?,
                journal: r.get(6)?,
                sequence: r.get(7)?,
            })
        }))?;
        let mut h = sha2::Sha256::new();
        h.update(sha.as_bytes());
        let mut totals = Totals::new();
        let mut read = 0i64;
        for g in rows {
            crate::jobs::checkpoint(1)?;
            let g = db(g)?;
            update_hash(&mut h, &g)?;
            add_total(&mut totals, &g.account, g.debit, g.credit)?;
            read += 1;
        }
        if read != count {
            return err("ANALYSIS_POPULATION_INTEGRITY");
        }
        Ok((hex::encode(h.finalize()), scale, totals))
    }
    fn save_run(
        &mut self,
        mission: &str,
        dataset: &str,
        kind: &str,
        pop: &str,
        parameters: &Value,
        source_ref: Option<(&str, &[u8])>,
        result: &Value,
    ) -> Result<String> {
        self.write()?;
        let run = id();
        let (name, sha, bytes) = match source_ref {
            Some((n, b)) => (Some(n), Some(hash(b)), Some(b)),
            None => (None, None, None),
        };
        let p = json_str(parameters)?;
        let content = json_str(result)?;
        let rh = hash_json(result)?;
        let tx = db(self.conn.transaction())?;
        let count: i64 = db(tx.query_row(
            "SELECT count(*) FROM data_run WHERE firm_id=? AND mission_id=? AND dataset_id=?",
            params![self.firm_id, mission, dataset],
            |r| r.get(0),
        ))?;
        if count >= 100 {
            return err("ANALYSIS_RUN_LIMIT");
        }
        db(tx.execute("INSERT INTO data_run(id,firm_id,mission_id,dataset_id,kind,rule_version,population_sha,parameters,source_name,source_sha,source,result_json,result_sha,created_by) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)",params![run,self.firm_id,mission,dataset,kind,ANALYSIS_RULE,pop,p,name,sha,bytes,content,rh,self.actor_id]))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "data_run_created",
            &run,
        )?;
        crate::jobs::commit_barrier()?;
        db(tx.commit())?;
        Ok(run)
    }
    pub fn reconcile(
        &mut self,
        mission: &str,
        dataset: &str,
        input: ImportSource,
        spec: ReferenceSpec,
    ) -> Result<Value> {
        let (start, end, currency) = self.import_scope(mission, true)?;
        validate_ref(&spec, &start, &end, &currency)?;
        self.dataset_scope(mission, dataset)?;
        let (name, bytes, kind) = source(input)?;
        let p = parse(&bytes, &kind, &spec.format)?;
        let (gl_sha, gl_spec): (String, String) = db(self.conn.query_row(
            "SELECT sha256,spec_json FROM import_dataset WHERE firm_id=? AND mission_id=? AND id=?",
            params![self.firm_id, mission, dataset],
            |r| Ok((r.get(0)?, r.get(1)?)),
        ))?;
        if hash(&bytes) == gl_sha {
            if kind != "xlsx" {
                return err("RECON_CIRCULAR_SOURCE");
            }
            let gl_spec: ImportSpec =
                serde_json::from_str(&gl_spec).map_err(|_| "IMPORT_INTEGRITY")?;
            let gl_parsed = parse(&bytes, "xlsx", &gl_spec.format)?;
            if p.sheet_path == gl_parsed.sheet_path {
                return err("RECON_CIRCULAR_SOURCE");
            }
        }
        if spec.date_format == "excel" && kind != "xlsx" {
            return err("IMPORT_RULES");
        }
        let (pop, scale, result) = match spec.kind.as_str() {
            "balance" => {
                let (pop, scale, totals) = self.balance_population(mission, dataset)?;
                let result = balance_from_totals(&totals, &p, &spec, scale)?;
                (pop, scale, result)
            }
            "bank" => {
                let (pop, scale, gl) = self.population(mission, dataset, &spec.bank_account)?;
                let result = bank_report(&gl, &p, &spec, scale)?;
                (pop, scale, result)
            }
            _ => return err("RECON_KIND"),
        };
        let run = self.save_run(
            mission,
            dataset,
            &spec.kind,
            &pop,
            &json!(spec),
            Some((&name, &bytes)),
            &result,
        )?;
        Ok(json!({"id":run,"result":result,"scale":scale}))
    }
    pub fn data_runs(&self, mission: &str, dataset: &str) -> Result<Value> {
        self.dataset_scope(mission, dataset)?;
        let mut q=db(self.conn.prepare("SELECT id,kind,rule_version,population_sha,source_name,source_sha,result_sha,created_at FROM data_run WHERE firm_id=? AND mission_id=? AND dataset_id=? ORDER BY created_at DESC,id DESC"))?;
        let rs=db(q.query_map(params![self.firm_id,mission,dataset],|r|Ok(json!({"id":r.get::<_,String>(0)?,"kind":r.get::<_,String>(1)?,"ruleVersion":r.get::<_,String>(2)?,"populationSha":r.get::<_,String>(3)?,"sourceName":r.get::<_,Option<String>>(4)?,"sourceSha":r.get::<_,Option<String>>(5)?,"resultSha":r.get::<_,String>(6)?,"createdAt":r.get::<_,String>(7)?}))))?;
        Ok(json!(db(rs.collect::<rusqlite::Result<Vec<_>>>())?))
    }
    fn run_result(
        &self,
        mission: &str,
        dataset: &str,
        run: &str,
    ) -> Result<(String, Value, Value, String, String)> {
        self.dataset_scope(mission, dataset)?;
        let(kind,p,res,pop,rh,version):(String,String,String,String,String,String)=self.conn.query_row("SELECT kind,parameters,result_json,population_sha,result_sha,rule_version FROM data_run WHERE firm_id=? AND mission_id=? AND dataset_id=? AND id=?",params![self.firm_id,mission,dataset,run],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).map_err(|_|"BUSINESS_ACCESS_DENIED")?;
        let result: Value = serde_json::from_str(&res).map_err(|_| "ANALYSIS_INTEGRITY")?;
        if hash_json(&result)? != rh {
            return err("ANALYSIS_INTEGRITY");
        }
        Ok((
            kind,
            serde_json::from_str(&p).map_err(|_| "ANALYSIS_INTEGRITY")?,
            result,
            pop,
            version,
        ))
    }
    pub fn data_run_detail(&self, mission: &str, dataset: &str, run: &str) -> Result<Value> {
        let (kind, p, result, pop, version) = self.run_result(mission, dataset, run)?;
        let mut q=db(self.conn.prepare("SELECT id,gl_rows_json,bank_rows_json,amount_minor,rationale FROM bank_match WHERE firm_id=? AND mission_id=? AND dataset_id=? AND run_id=? ORDER BY created_at,id"))?;
        let rs = db(
            q.query_map(params![self.firm_id, mission, dataset, run], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            }),
        )?;
        let mut matches = vec![];
        for r in rs {
            let (id, g, b, a, reason) = db(r)?;
            matches.push(json!({"id":id,"glRows":serde_json::from_str::<Value>(&g).map_err(|_|"ANALYSIS_INTEGRITY")?,"bankRows":serde_json::from_str::<Value>(&b).map_err(|_|"ANALYSIS_INTEGRITY")?,"amountMinor":a,"rationale":reason}))
        }
        let mut q=db(self.conn.prepare("SELECT subject,decision,rationale,created_at FROM analysis_note WHERE firm_id=? AND mission_id=? AND dataset_id=? AND run_id=? ORDER BY created_at,id"))?;
        let notes=db(q.query_map(params![self.firm_id,mission,dataset,run],|r|Ok(json!({"subject":r.get::<_,String>(0)?,"decision":r.get::<_,String>(1)?,"rationale":r.get::<_,String>(2)?,"createdAt":r.get::<_,String>(3)?}))))?;
        Ok(
            json!({"id":run,"kind":kind,"parameters":p,"result":result,"populationSha":pop,"ruleVersion":version,"matches":matches,"notes":db(notes.collect::<rusqlite::Result<Vec<_>>>())?}),
        )
    }
    pub fn confirm_bank(
        &mut self,
        mission: &str,
        dataset: &str,
        run: &str,
        gids: Vec<i64>,
        bids: Vec<i64>,
        rationale: &str,
    ) -> Result<String> {
        self.import_scope(mission, true)?;
        let (kind, p, result, _, version) = self.run_result(mission, dataset, run)?;
        if kind != "bank"
            || ![ANALYSIS_RULE, LEGACY_RULE].contains(&version.as_str())
            || gids.is_empty()
            || bids.is_empty()
            || gids.len() > 20
            || bids.len() > 20
            || gids.len() > 1 && bids.len() > 1
            || gids.iter().collect::<HashSet<_>>().len() != gids.len()
            || bids.iter().collect::<HashSet<_>>().len() != bids.len()
        {
            return err("RECON_GROUP");
        }
        let rationale = text(rationale, 1000, true)?;
        let spec: ReferenceSpec = serde_json::from_value(p).map_err(|_| "ANALYSIS_INTEGRITY")?;
        let gl: Vec<BankRow> =
            serde_json::from_value(result["glRows"].clone()).map_err(|_| "ANALYSIS_INTEGRITY")?;
        let bank: Vec<BankRow> =
            serde_json::from_value(result["bankRows"].clone()).map_err(|_| "ANALYSIS_INTEGRITY")?;
        let select = |data: &[BankRow], ids: &[i64]| -> Result<Vec<BankRow>> {
            ids.iter()
                .map(|id| {
                    data.iter()
                        .find(|x| x.source_row == *id)
                        .cloned()
                        .ok_or("RECON_GROUP".into())
                })
                .collect()
        };
        let g = select(&gl, &gids)?;
        let b = select(&bank, &bids)?;
        let sum = |v: &[BankRow]| -> Result<i128> {
            v.iter().try_fold(0i128, |a, r| {
                Ok(a + r
                    .amount_minor
                    .parse::<i128>()
                    .map_err(|_| "ANALYSIS_INTEGRITY")?)
            })
        };
        let a = sum(&g)?;
        if a == 0
            || a != sum(&b)?
            || g.iter()
                .chain(&b)
                .any(|r| r.amount_minor.starts_with('-') != (a < 0))
        {
            return err("RECON_SUM");
        }
        for x in &g {
            for y in &b {
                if (ordinal(&x.date)? - ordinal(&y.date)?).abs() > spec.days as i64 {
                    return err("RECON_WINDOW");
                }
            }
        }
        let id = id();
        let tx = db(self.conn.transaction())?;
        db(tx.execute("INSERT INTO bank_match(firm_id,mission_id,dataset_id,run_id,id,gl_rows_json,bank_rows_json,amount_minor,rationale,created_by) VALUES(?,?,?,?,?,?,?,?,?,?)",params![self.firm_id,mission,dataset,run,id,json_str(&gids)?,json_str(&bids)?,a.to_string(),rationale,self.actor_id]))?;
        for (side, ids) in [("gl", gids), ("bank", bids)] {
            for row in ids {
                let res = tx.execute(
                    "INSERT INTO bank_allocation VALUES(?,?,?,?,?,?,?)",
                    params![self.firm_id, mission, dataset, run, id, side, row],
                );
                if res.is_err() {
                    return err("RECON_ALREADY_ALLOCATED");
                }
            }
        }
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "bank_match_confirmed",
            &id,
        )?;
        db(tx.commit())?;
        Ok(id)
    }
    pub fn annotate_run(
        &mut self,
        mission: &str,
        dataset: &str,
        run: &str,
        subject: &str,
        decision: &str,
        rationale: &str,
    ) -> Result<String> {
        self.import_scope(mission, true)?;
        self.run_result(mission, dataset, run)?;
        let subject = text(subject, 180, true)?;
        let rationale = text(rationale, 1000, true)?;
        if !["investigate", "explained"].contains(&decision) {
            return err("ANALYSIS_DECISION");
        }
        let id = id();
        let tx = db(self.conn.transaction())?;
        db(tx.execute("INSERT INTO analysis_note(firm_id,mission_id,dataset_id,run_id,id,subject,decision,rationale,created_by) VALUES(?,?,?,?,?,?,?,?,?)",params![self.firm_id,mission,dataset,run,id,subject,decision,rationale,self.actor_id]))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "analysis_note_added",
            &id,
        )?;
        db(tx.commit())?;
        Ok(id)
    }
}
fn analytics_report(
    work: &Connection,
    gl: impl Iterator<Item = Result<Gl>>,
    spec: &AnalyticsSpec,
    start: &str,
    end: &str,
) -> Result<Value> {
    if spec.cutoff_days > 31 || spec.near_days > 31 {
        return err("ANALYSIS_RULES");
    }
    let account = text(&spec.account, 80, false)?;
    let first = ordinal(start)?;
    let last = ordinal(end)?;
    // Main SQLCipher database, not SQLite TEMP: all working pages are encrypted.
    // Tables/indexes start empty and are populated incrementally in a rollback-only
    // transaction, avoiding unbounded sort buffers and Rust maps.
    db(work.execute_batch("
        CREATE TABLE analysis_work_exact(account TEXT,date TEXT,label TEXT,debit INTEGER,credit INTEGER,journal TEXT,sequence TEXT,row INTEGER,
            PRIMARY KEY(account,date,label,debit,credit,journal,sequence,row)) WITHOUT ROWID;
        CREATE TABLE analysis_work_near(account TEXT,debit INTEGER,credit INTEGER,day INTEGER,first_row INTEGER,last_row INTEGER,
            PRIMARY KEY(account,debit,credit,day)) WITHOUT ROWID;
        CREATE TABLE analysis_work_sequence(journal TEXT,number TEXT,PRIMARY KEY(journal,number)) WITHOUT ROWID;
    "))?;
    let mut exact_insert =
        db(work.prepare("INSERT INTO analysis_work_exact VALUES(?,?,?,?,?,?,?,?)"))?;
    let mut near_insert = db(work.prepare("INSERT INTO analysis_work_near VALUES(?,?,?,?,?,?) ON CONFLICT(account,debit,credit,day) DO UPDATE SET first_row=min(first_row,excluded.first_row),last_row=max(last_row,excluded.last_row)"))?;
    let mut sequence_insert =
        db(work.prepare("INSERT OR IGNORE INTO analysis_work_sequence VALUES(?,?)"))?;
    let (mut count, mut missed, mut nonnumeric, mut cutoff_count) = (0, 0, 0, 0);
    let (mut debit, mut credit) = (0i128, 0i128);
    let mut digits = [0u64; 9];
    let mut cutoff = vec![];
    for g in gl {
        let g = g?;
        if !account.is_empty() && g.account != account {
            continue;
        }
        crate::jobs::checkpoint(1)?;
        count += 1;
        debit += g.debit as i128;
        credit += g.credit as i128;
        let day = ordinal(&g.date)?;
        db(exact_insert.execute(params![
            g.account, g.date, g.label, g.debit, g.credit, g.journal, g.sequence, g.row
        ]))?;
        db(near_insert.execute(params![g.account, g.debit, g.credit, day, g.row, g.row]))?;
        if day - first < spec.cutoff_days as i64 || last - day < spec.cutoff_days as i64 {
            cutoff_count += 1;
            if cutoff.len() < MAX_FINDINGS {
                cutoff.push(
                    json!({"sourceRow":g.row,"date":g.date,"account":g.account,"label":g.label}),
                )
            }
        }
        let v = g.debit.max(g.credit);
        if v > 0 {
            digits[(v.to_string().as_bytes()[0] - b'1') as usize] += 1
        }
        if g.journal.is_empty() || g.sequence.is_empty() {
            missed += 1
        } else if let Ok(n) = g.sequence.parse::<u64>() {
            // A fixed-width decimal text preserves the full u64 range and numeric order.
            let key = format!("{} / {}", g.journal, &g.date[..4]);
            db(sequence_insert.execute(params![key, format!("{n:020}")]))?;
        } else {
            nonnumeric += 1
        }
    }
    drop(exact_insert);
    drop(near_insert);
    drop(sequence_insert);
    let mut dup = vec![];
    let mut dup_count = 0;
    // Ordered primary-key scans: only the current group's key/count and 50 source IDs.
    type ExactKey = (String, String, String, i64, i64, String, String);
    let emit = |key: ExactKey,
                n: usize,
                ids: Vec<i64>,
                dup: &mut Vec<Value>,
                dup_count: &mut usize| {
        if n > 1 {
            *dup_count += 1;
            if dup.len() < MAX_FINDINGS {
                let (a, d, l, db, cr, j, s) = key;
                dup.push(json!({"account":a,"date":d,"label":l,"debitMinor":db.to_string(),"creditMinor":cr.to_string(),"journal":j,"sequence":s,"count":n,"sourceRows":ids}))
            }
        }
    };
    {
        let mut q=db(work.prepare("SELECT account,date,label,debit,credit,journal,sequence,row FROM analysis_work_exact ORDER BY account,date,label,debit,credit,journal,sequence,row"))?;
        let mut rs = db(q.query([]))?;
        let mut previous: Option<ExactKey> = None;
        let mut n = 0;
        let mut ids = Vec::new();
        while let Some(r) = db(rs.next())? {
            crate::jobs::checkpoint(1)?;
            let key: ExactKey = (
                db(r.get(0))?,
                db(r.get(1))?,
                db(r.get(2))?,
                db(r.get(3))?,
                db(r.get(4))?,
                db(r.get(5))?,
                db(r.get(6))?,
            );
            if previous.as_ref() != Some(&key) {
                if let Some(old) = previous.replace(key) {
                    emit(old, n, std::mem::take(&mut ids), &mut dup, &mut dup_count);
                }
                n = 0;
            }
            n += 1;
            if ids.len() < 50 {
                ids.push(db(r.get(7))?);
            }
        }
        if let Some(old) = previous {
            emit(old, n, ids, &mut dup, &mut dup_count);
        }
    }
    let mut near_pairs = vec![];
    let mut near_count = 0;
    {
        let mut q=db(work.prepare("SELECT account,debit,credit,day,first_row,last_row FROM analysis_work_near ORDER BY account,debit,credit,day"))?;
        let mut rs = db(q.query([]))?;
        let mut previous: Option<((String, i64, i64), i64, i64)> = None;
        while let Some(r) = db(rs.next())? {
            crate::jobs::checkpoint(1)?;
            let key: (String, i64, i64) = (db(r.get(0))?, db(r.get(1))?, db(r.get(2))?);
            let day: i64 = db(r.get(3))?;
            let first_row: i64 = db(r.get(4))?;
            let last_row: i64 = db(r.get(5))?;
            if let Some((prev_key, prev_day, prev_last)) = &previous {
                let delta = day - *prev_day;
                if prev_key == &key && delta > 0 && delta <= spec.near_days as i64 {
                    near_count += 1;
                    if near_pairs.len() < MAX_FINDINGS {
                        near_pairs.push(json!({"account":key.0,"debitMinor":key.1.to_string(),"creditMinor":key.2.to_string(),"firstRow":prev_last,"secondRow":first_row,"days":delta}));
                    }
                }
            }
            previous = Some((key, day, last_row));
        }
    }
    let mut gaps = vec![];
    let mut gap_count = 0;
    {
        let mut q = db(work
            .prepare("SELECT journal,number FROM analysis_work_sequence ORDER BY journal,number"))?;
        let mut rs = db(q.query([]))?;
        let mut previous: Option<(String, u64)> = None;
        while let Some(r) = db(rs.next())? {
            crate::jobs::checkpoint(1)?;
            let j: String = db(r.get(0))?;
            let num: String = db(r.get(1))?;
            let n: u64 = num.parse().map_err(|_| "ANALYSIS_INTEGRITY")?;
            if let Some((old, p)) = &previous {
                if old == &j && n - *p > 1 {
                    gap_count += 1;
                    if gaps.len() < MAX_FINDINGS {
                        gaps.push(json!({"journal":j,"firstMissing":(p+1).to_string(),"lastMissing":(n-1).to_string()}));
                    }
                }
            }
            previous = Some((j, n));
        }
    }
    if count == 0 {
        return err("ANALYSIS_EMPTY_POPULATION");
    }
    let eligible: u64 = digits.iter().sum();
    let expected = [
        30.103, 17.609, 12.494, 9.691, 7.918, 6.695, 5.799, 5.115, 4.576,
    ];
    let benford:Vec<_>=digits.iter().enumerate().map(|(i,n)|json!({"digit":i+1,"count":n,"expectedPct":expected[i],"observedPct":if eligible==0{0.0}else{100.0*(*n as f64)/(eligible as f64)}})).collect();
    Ok(
        json!({"kind":"analytics","records":count,"debitMinor":debit.to_string(),"creditMinor":credit.to_string(),"duplicateGroups":dup,"duplicateGroupCount":dup_count,"nearPairs":near_pairs,"nearPairCount":near_count,"cutoffRows":cutoff,"cutoffCount":cutoff_count,"sequenceGaps":gaps,"sequenceGapCount":gap_count,"sequenceMissingMetadata":missed,"sequenceNonNumeric":nonnumeric,"benford":benford,"benfordEligible":eligible,"interpretation":"Indicateurs à examiner, jamais preuve de fraude. Proximité : paires adjacentes à dates différentes, non exhaustive. Séquences numériques par journal/année, références répétées multiligne possibles ; filtre compte peut créer des ruptures artificielles. Benford descriptif, population hétérogène et taille à apprécier."}),
    )
}
impl Repository {
    fn analytics_population(
        &self,
        mission: &str,
        dataset: &str,
        spec: &AnalyticsSpec,
        start: &str,
        end: &str,
    ) -> Result<(String, u32, Value)> {
        self.dataset_scope(mission, dataset)?;
        let(sha,scale,count):(String,u32,i64)=db(self.conn.query_row("SELECT sha256,scale,row_count FROM import_dataset WHERE firm_id=? AND mission_id=? AND id=?",params![self.firm_id,mission,dataset],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))))?;
        let work = db(self.conn.unchecked_transaction())?;
        let mut q=db(work.prepare("SELECT source_row,account,entry_date,label,debit_minor,credit_minor,journal,sequence_ref FROM import_entry WHERE firm_id=? AND mission_id=? AND dataset_id=? ORDER BY source_row"))?;
        let rows = db(q.query_map(params![self.firm_id, mission, dataset], |r| {
            Ok(Gl {
                row: r.get(0)?,
                account: r.get(1)?,
                date: r.get(2)?,
                label: r.get(3)?,
                debit: r.get(4)?,
                credit: r.get(5)?,
                journal: r.get(6)?,
                sequence: r.get(7)?,
            })
        }))?;
        let mut h = sha2::Sha256::new();
        h.update(sha.as_bytes());
        let mut read = 0i64;
        let result = analytics_report(
            &work,
            rows.map(|r| {
                crate::jobs::checkpoint(1)?;
                let g = db(r)?;
                update_hash(&mut h, &g)?;
                read += 1;
                Ok(g)
            }),
            spec,
            start,
            end,
        )?;
        drop(q);
        db(work.rollback())?;
        if read != count {
            return err("ANALYSIS_POPULATION_INTEGRITY");
        }
        Ok((hex::encode(h.finalize()), scale, result))
    }
    pub fn analytics(
        &mut self,
        mission: &str,
        dataset: &str,
        spec: AnalyticsSpec,
    ) -> Result<Value> {
        let (start, end, _) = self.import_scope(mission, true)?;
        let (pop, scale, result) =
            self.analytics_population(mission, dataset, &spec, &start, &end)?;
        let id = self.save_run(
            mission,
            dataset,
            "analytics",
            &pop,
            &json!(spec),
            None,
            &result,
        )?;
        Ok(json!({"id":id,"scale":scale,"result":result}))
    }
    fn run_source(
        &self,
        mission: &str,
        dataset: &str,
        run: &str,
    ) -> Result<(String, String, Zeroizing<Vec<u8>>)> {
        self.dataset_scope(mission, dataset)?;
        let(name,sha,bytes):(String,String,Vec<u8>)=self.conn.query_row("SELECT source_name,source_sha,source FROM data_run WHERE firm_id=? AND mission_id=? AND dataset_id=? AND id=?",params![self.firm_id,mission,dataset,run],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|_|"ANALYSIS_SOURCE_UNAVAILABLE")?;
        let bytes = Zeroizing::new(bytes);
        if hash(&bytes) != sha {
            return err("ANALYSIS_INTEGRITY");
        }
        Ok((name, sha, bytes))
    }
    pub fn data_run_original(&mut self, mission: &str, dataset: &str, run: &str) -> Result<Value> {
        let (name, sha, bytes) = self.run_source(mission, dataset, run)?;
        let tx = db(self.conn.transaction())?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "reference_original_read",
            run,
        )?;
        db(tx.commit())?;
        Ok(
            json!({"fileName":name,"sha256":sha,"contentBase64":STANDARD.encode(&*bytes),"mime":"application/octet-stream"}),
        )
    }
    pub fn replay_run(&self, mission: &str, dataset: &str, run: &str) -> Result<Value> {
        let (kind, p, result, old_pop, version) = self.run_result(mission, dataset, run)?;
        if ![ANALYSIS_RULE, LEGACY_RULE].contains(&version.as_str()) {
            return err("ANALYSIS_RULE_VERSION");
        }
        if kind == "balance" {
            let spec: ReferenceSpec =
                serde_json::from_value(p).map_err(|_| "ANALYSIS_INTEGRITY")?;
            let (start, end, currency) = self.import_scope(mission, false)?;
            validate_ref(&spec, &start, &end, &currency)?;
            let (pop, scale, totals) = self.balance_population(mission, dataset)?;
            let (name, _, bytes) = self.run_source(mission, dataset, run)?;
            let ext = if name.to_lowercase().ends_with(".xlsx") {
                "xlsx"
            } else {
                "csv"
            };
            let parsed = parse_with_row_mode(&bytes, ext, &spec.format, version == LEGACY_RULE)?;
            let new_result = balance_from_totals(&totals, &parsed, &spec, scale)?;
            return Ok(
                json!({"matches":pop==old_pop&&hash_json(&new_result)?==hash_json(&result)?,"populationSha":pop,"resultSha":hash_json(&new_result)?,"ruleVersion":version}),
            );
        }
        if kind == "analytics" {
            let spec: AnalyticsSpec =
                serde_json::from_value(p).map_err(|_| "ANALYSIS_INTEGRITY")?;
            let (start, end, _) = self.import_scope(mission, false)?;
            let (pop, _, new_result) =
                self.analytics_population(mission, dataset, &spec, &start, &end)?;
            return Ok(
                json!({"matches":pop==old_pop&&hash_json(&new_result)?==hash_json(&result)?,"populationSha":pop,"resultSha":hash_json(&new_result)?,"ruleVersion":version}),
            );
        }
        let spec: ReferenceSpec = serde_json::from_value(p).map_err(|_| "ANALYSIS_INTEGRITY")?;
        let (pop, scale, gl) = self.population(mission, dataset, &spec.bank_account)?;
        let (start, end, currency) = self.import_scope(mission, false)?;
        validate_ref(&spec, &start, &end, &currency)?;
        let (name, _, bytes) = self.run_source(mission, dataset, run)?;
        let ext = if name.to_lowercase().ends_with(".xlsx") {
            "xlsx"
        } else {
            "csv"
        };
        let parsed = parse_with_row_mode(&bytes, ext, &spec.format, version == LEGACY_RULE)?;
        let new_result = bank_report(&gl, &parsed, &spec, scale)?;
        Ok(
            json!({"matches":pop==old_pop&&hash_json(&new_result)?==hash_json(&result)?,"populationSha":pop,"resultSha":hash_json(&new_result)?,"ruleVersion":version}),
        )
    }
}
