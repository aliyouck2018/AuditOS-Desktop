//! M4.2/3. Immutable, mission-scoped candidate methodology and human planning decisions.
use super::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    io::{Cursor, Read},
};

const PACK: &[u8] = include_bytes!("../../../packs/standard/std-1.0.0-rc.1.zip");
const VERSION: &str = "1.0.0-rc.1";
const HASH: &str = "7062feeee94cbd63fb2d1ecd031a1a7979712870c3117aa59685ffee0753e675";
fn hash(b: &[u8]) -> String {
    hex::encode(Sha256::digest(b))
}
fn decode(raw: &[u8]) -> Result<Value> {
    if raw.len() > 2_000_000 {
        return Err("M4_CATALOGUE_INTEGRITY".into());
    }
    let c: Value = serde_json::from_slice(raw).map_err(|_| "M4_CATALOGUE_INTEGRITY")?;
    if c["manifest"]["pack_id"] != "STD"
        || c["manifest"]["schema_version"] != 1
        || c["manifest"]["review_status"] != "candidate_unreviewed"
    {
        return Err("M4_CATALOGUE_INTEGRITY".into());
    }
    let catalog = c["catalogues"]
        .as_object()
        .ok_or("M4_CATALOGUE_INTEGRITY")?;
    for t in [
        "cycles",
        "assertions",
        "risks",
        "controls",
        "questions",
        "procedures",
        "tests",
        "workpapers",
    ] {
        let rows = catalog
            .get(t)
            .and_then(Value::as_array)
            .ok_or("M4_CATALOGUE_INTEGRITY")?;
        let mut ids = HashSet::new();
        if rows.len() != c["manifest"]["counts"][t].as_u64().unwrap_or(0) as usize
            || rows
                .iter()
                .any(|v| v["id"].as_str().is_none_or(|s| !ids.insert(s)))
        {
            return Err("M4_CATALOGUE_INTEGRITY".into());
        }
    }
    Ok(c)
}
fn bundled() -> Result<(Vec<u8>, Value)> {
    let mut zip = zip::ZipArchive::new(Cursor::new(PACK)).map_err(|_| "M4_CATALOGUE_INTEGRITY")?;
    if zip.len() != 1 {
        return Err("M4_CATALOGUE_INTEGRITY".into());
    }
    let mut raw = vec![];
    zip.by_name("catalogue.json")
        .map_err(|_| "M4_CATALOGUE_INTEGRITY")?
        .take(2_000_001)
        .read_to_end(&mut raw)
        .map_err(|_| "M4_CATALOGUE_INTEGRITY")?;
    if hash(&raw) != HASH {
        return Err("M4_CATALOGUE_INTEGRITY".into());
    }
    let value = decode(&raw)?;
    if value["manifest"]["pack_version"] != VERSION {
        return Err("M4_CATALOGUE_INTEGRITY".into());
    }
    Ok((raw, value))
}
fn find<'a>(cat: &'a Value, table: &str, key: &str) -> Result<&'a Value> {
    cat["catalogues"][table]
        .as_array()
        .and_then(|a| a.iter().find(|v| v["id"] == key))
        .ok_or("M4_TEMPLATE_INVALID".into())
}
fn one_of(value: &str, allowed: &[&str]) -> Result<()> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err("BUSINESS_INVALID_FIELD".into())
    }
}
fn distinct(ids: &[String], max: usize, nonempty: bool) -> Result<()> {
    if (nonempty && ids.is_empty())
        || ids.len() > max
        || ids.iter().collect::<HashSet<_>>().len() != ids.len()
        || ids
            .iter()
            .any(|s| s.is_empty() || s.len() > 128 || s.contains('\0'))
    {
        return Err("M4_RELATION_INVALID".into());
    }
    Ok(())
}
fn has(list: &Value, id: &str) -> bool {
    list.as_array().is_some_and(|a| a.iter().any(|v| v == id))
}
fn serial<T: Serialize>(v: &T) -> Result<Value> {
    serde_json::to_value(v).map_err(|_| "M4_DATA_INTEGRITY".into())
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum MethodChange {
    Scope {
        cycle_ids: Vec<String>,
        rationale: String,
    },
    Risk {
        entity_id: Option<String>,
        template_id: Option<String>,
        cycle_id: String,
        scope: String,
        title: String,
        description: String,
        assertion_ids: Vec<String>,
        accounts: Vec<String>,
        dataset_id: Option<String>,
        likelihood: String,
        impact: String,
        residual: String,
        significant: Option<bool>,
        state: String,
        rationale: String,
        evidence_ids: Vec<String>,
    },
    Control {
        entity_id: Option<String>,
        template_id: Option<String>,
        title: String,
        risk_ids: Vec<String>,
        owner: String,
        frequency: String,
        design: String,
        effectiveness: String,
        conclusion: String,
        evidence_ids: Vec<String>,
    },
    Question {
        control_id: String,
        question_id: String,
        response: String,
        comment: String,
        evidence_ids: Vec<String>,
    },
    Procedure {
        entity_id: Option<String>,
        template_id: Option<String>,
        title: String,
        risk_ids: Vec<String>,
        assignee_id: String,
        objective: String,
        method: String,
        rationale: String,
        state: String,
        dataset_id: Option<String>,
        run_id: Option<String>,
    },
}
#[derive(Clone)]
struct Row {
    id: String,
    kind: String,
    rev: i64,
    content: Value,
    author: String,
    at: String,
}
fn row_value(r: &Row) -> Value {
    json!({"id":r.id,"kind":r.kind,"revision":r.rev,"content":r.content,"authorId":r.author,"createdAt":r.at})
}
fn get<'a>(rows: &'a [Row], kind: &str, id: &str) -> Result<&'a Row> {
    rows.iter()
        .find(|r| r.kind == kind && r.id == id)
        .ok_or("M4_RELATION_INVALID".into())
}
// Conservative invalidation also catches a control whose link was removed.
fn linked_control_rev(rows: &[Row], _rid: &str) -> i64 {
    rows.iter()
        .filter(|r| r.kind == "control" || r.kind == "question")
        .map(|r| r.rev)
        .max()
        .unwrap_or(0)
}
fn risk_fresh(r: &Row, rows: &[Row], a: i64, m: i64) -> bool {
    r.content["assessmentVersion"] == a
        && r.content["materialityVersion"] == m
        && a > 0
        && m > 0
        && r.content["controlRevision"] == linked_control_rev(rows, &r.id)
}
fn procedure_fresh(r: &Row, rows: &[Row], a: i64, m: i64) -> bool {
    if r.content["assessmentVersion"] != a || r.content["materialityVersion"] != m {
        return false;
    }
    r.content["riskLinks"].as_array().is_some_and(|links| {
        !links.is_empty()
            && links.iter().all(|link| {
                let id = link["id"].as_str().unwrap_or("");
                get(rows, "risk", id).is_ok_and(|risk| {
                    risk.rev == link["revision"].as_i64().unwrap_or(-1)
                        && risk.content["state"] == "evaluated"
                        && risk_fresh(risk, rows, a, m)
                })
            })
    })
}
impl Repository {
    fn m4_binding(&self, mission: &str) -> Result<Option<(String, String, String, String)>> {
        db(self.conn.query_row("SELECT pack_id,pack_version,sha256,rationale FROM m4_binding WHERE firm_id=? AND mission_id=?",params![self.firm_id,mission],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional())
    }
    fn m4_pinned(&self, mission: &str) -> Result<Value> {
        let (pack, version, sha, _) = self.m4_binding(mission)?.ok_or("M4_CATALOGUE_NOT_BOUND")?;
        let raw:Vec<u8>=db(self.conn.query_row("SELECT content FROM m4_catalogue WHERE firm_id=? AND pack_id=? AND pack_version=? AND sha256=?",params![self.firm_id,pack,version,sha],|r|r.get(0)))?;
        if hash(&raw) != sha {
            return Err("M4_CATALOGUE_INTEGRITY".into());
        }
        let result = decode(&raw)?;
        if result["manifest"]["pack_version"] != version {
            return Err("M4_CATALOGUE_INTEGRITY".into());
        }
        Ok(result)
    }
    pub fn methodology_catalogue(&self, mission: &str) -> Result<Value> {
        self.planning_scope(mission, false)?;
        match self.m4_binding(mission)? {
            Some((_, _, sha, _)) => {
                Ok(json!({"bound":true,"sha256":sha,"data":self.m4_pinned(mission)?}))
            }
            None => {
                let (_, c) = bundled()?;
                Ok(json!({"bound":false,"sha256":HASH,"data":c}))
            }
        }
    }
    pub fn bind_methodology(
        &mut self,
        mission: &str,
        expected_hash: &str,
        rationale: &str,
        candidate_ack: bool,
    ) -> Result<Value> {
        self.planning_scope(mission, true)?;
        if !candidate_ack {
            return Err("M4_CANDIDATE_ACK_REQUIRED".into());
        }
        if expected_hash != HASH {
            return Err("M4_CATALOGUE_CHANGED".into());
        }
        if self.m4_binding(mission)?.is_some() {
            return Err("M4_CATALOGUE_ALREADY_BOUND".into());
        }
        let (raw, _) = bundled()?;
        let reason = text(rationale, 4000, true)?;
        let tx = db(self.conn.transaction())?;
        db(tx.execute("INSERT INTO m4_catalogue(firm_id,pack_id,pack_version,sha256,content) VALUES(?,'STD',?,?,?) ON CONFLICT(firm_id,pack_id,pack_version) DO NOTHING",params![self.firm_id,VERSION,HASH,raw]))?;
        let stored: Vec<u8> = db(tx.query_row(
            "SELECT content FROM m4_catalogue WHERE firm_id=? AND pack_id='STD' AND pack_version=?",
            params![self.firm_id, VERSION],
            |r| r.get(0),
        ))?;
        if hash(&stored) != HASH {
            return Err("M4_CATALOGUE_INTEGRITY".into());
        }
        db(tx.execute("INSERT INTO m4_binding(firm_id,mission_id,pack_id,pack_version,sha256,rationale,created_by) VALUES(?,?,'STD',?,?,?,?)",params![self.firm_id,mission,VERSION,HASH,reason,self.actor_id]))?;
        db(tx.execute(
            "UPDATE mission SET pack_version=?,methodology_version=? WHERE firm_id=? AND id=?",
            params![VERSION, VERSION, self.firm_id, mission],
        ))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "methodology_candidate_bound",
            HASH,
        )?;
        db(tx.commit())?;
        self.methodology_detail(mission)
    }
    fn m4_rows(&self, mission: &str) -> Result<Vec<Row>> {
        let mut q=db(self.conn.prepare("SELECT entity_id,kind,revision,content_json,created_by,created_at FROM m4_record r WHERE firm_id=? AND mission_id=? AND revision=(SELECT MAX(x.revision) FROM m4_record x WHERE x.firm_id=r.firm_id AND x.mission_id=r.mission_id AND x.kind=r.kind AND x.entity_id=r.entity_id) ORDER BY kind,entity_id LIMIT 2001"))?;
        let rows = db(q.query_map(params![self.firm_id, mission], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
            ))
        }))?;
        let mut out = vec![];
        let mut total_bytes = 0usize;
        for row in rows {
            let (id, kind, rev, c, author, at) = db(row)?;
            total_bytes += c.len();
            if total_bytes > 16 * 1024 * 1024 {
                return Err("M4_RECORD_LIMIT".into());
            }
            let content = serde_json::from_str(&c).map_err(|_| "M4_DATA_INTEGRITY")?;
            out.push(Row {
                id,
                kind,
                rev,
                content,
                author,
                at,
            })
        }
        if out.len() > 2000 {
            return Err("M4_RECORD_LIMIT".into());
        }
        Ok(out)
    }
    fn m4_revision(&self, mission: &str) -> Result<i64> {
        db(self.conn.query_row(
            "SELECT COALESCE(MAX(revision),0) FROM m4_record WHERE firm_id=? AND mission_id=?",
            params![self.firm_id, mission],
            |r| r.get(0),
        ))
    }
    fn m4_context(&self, mission: &str) -> Result<(i64, i64)> {
        let a = self.planning_version(mission, "entity_assessment")?;
        let m = self.planning_version(mission, "materiality_version")?;
        if a == 0 || m == 0 {
            return Ok((a, 0));
        }
        let ma:i64=db(self.conn.query_row("SELECT assessment_version FROM materiality_version WHERE firm_id=? AND mission_id=? AND version=?",params![self.firm_id,mission,m],|r|r.get(0)))?;
        Ok((a, if ma == a { m } else { 0 }))
    }
    pub fn methodology_detail(&self, mission: &str) -> Result<Value> {
        self.planning_scope(mission, false)?;
        let binding = self.m4_binding(mission)?;
        let rows = self.m4_rows(mission)?;
        let (a, m) = self.m4_context(mission)?;
        let mut records = vec![];
        let mut uncovered = vec![];
        let mut pending = vec![];
        for row in &rows {
            let mut v = row_value(row);
            if row.kind == "risk" {
                let fresh = risk_fresh(row, &rows, a, m);
                v["stale"] = json!(!fresh);
                if row.content["state"] == "draft" || !fresh {
                    pending.push(row.id.clone())
                } else if row.content["state"] == "evaluated"
                    && !rows.iter().any(|r| {
                        r.kind == "procedure"
                            && r.content["state"] == "planned"
                            && procedure_fresh(r, &rows, a, m)
                            && has(&r.content["riskIds"], &row.id)
                    })
                {
                    uncovered.push(row.id.clone());
                }
            }
            if row.kind == "question" {
                v["stale"] = json!(get(
                    &rows,
                    "control",
                    row.content["controlId"].as_str().unwrap_or("")
                )
                .map(|c| Some(c.rev) != row.content["controlRevision"].as_i64())
                .unwrap_or(true))
            }
            if row.kind == "procedure" {
                v["stale"] = json!(!procedure_fresh(row, &rows, a, m))
            }
            records.push(v);
        }
        Ok(
            json!({"binding":binding.map(|(pack,version,sha,reason)|json!({"packId":pack,"version":version,"sha256":sha,"rationale":reason,"status":"candidate_unreviewed"})),"revision":self.m4_revision(mission)?,"assessmentVersion":a,"materialityVersion":m,"records":records,"uncoveredRiskIds":uncovered,"pendingRiskIds":pending,"coverageNotice":"Liens de planification uniquement ; pas de conclusion de suffisance ni visa."}),
        )
    }
    pub fn methodology_history(
        &self,
        mission: &str,
        kind: &str,
        entity: &str,
        before: i64,
    ) -> Result<Value> {
        self.planning_scope(mission, false)?;
        one_of(kind, &["scope", "risk", "control", "question", "procedure"])?;
        if before <= 0 {
            return Err("BUSINESS_INVALID_FIELD".into());
        }
        let mut q=db(self.conn.prepare("SELECT revision,content_json,created_by,created_at FROM m4_record WHERE firm_id=? AND mission_id=? AND kind=? AND entity_id=? AND revision<? ORDER BY revision DESC LIMIT 25"))?;
        let rows = db(
            q.query_map(params![self.firm_id, mission, kind, entity, before], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            }),
        )?;
        let mut out = vec![];
        for row in rows {
            let (rev, c, author, at) = db(row)?;
            let content = serde_json::from_str::<Value>(&c).map_err(|_| "M4_DATA_INTEGRITY")?;
            out.push(json!({"revision":rev,"content":content,"authorId":author,"createdAt":at}))
        }
        Ok(json!(out))
    }
    pub fn methodology_change(
        &mut self,
        mission: &str,
        expected: i64,
        change: MethodChange,
    ) -> Result<Value> {
        let (_, client) = self.planning_scope(mission, true)?;
        let catalog = self.m4_pinned(mission)?;
        let current = self.m4_revision(mission)?;
        if current != expected {
            return Err("M4_VERSION_CONFLICT".into());
        }
        if current >= 20000 {
            return Err("M4_RECORD_LIMIT".into());
        }
        let rows = self.m4_rows(mission)?;
        let (a, m) = self.m4_context(mission)?;
        let mut content = serial(&change)?;
        let scoped = get(&rows, "scope", "scope").ok();
        let (kind, key) = match &change {
            MethodChange::Scope {
                cycle_ids,
                rationale,
            } => {
                distinct(cycle_ids, 17, true)?;
                text(rationale, 4000, true)?;
                for c in cycle_ids {
                    find(&catalog, "cycles", c)?;
                }
                if rows.iter().any(|r| {
                    r.kind == "risk" && !cycle_ids.iter().any(|c| r.content["cycleId"] == *c)
                }) {
                    return Err("M4_SCOPE_HAS_RISKS".into());
                }
                ("scope", "scope".into())
            }
            MethodChange::Risk {
                entity_id,
                template_id,
                cycle_id,
                scope,
                title,
                description,
                assertion_ids,
                accounts,
                dataset_id,
                likelihood,
                impact,
                residual,
                significant,
                state,
                rationale,
                evidence_ids,
            } => {
                let scope_row = scoped.ok_or("M4_SCOPE_REQUIRED")?;
                if !has(&scope_row.content["cycleIds"], cycle_id) {
                    return Err("M4_SCOPE_REQUIRED".into());
                }
                let key = if let Some(id) = entity_id {
                    let existing = get(&rows, "risk", id)?;
                    if existing.content["templateId"] != json!(template_id)
                        || existing.content["cycleId"] != *cycle_id
                    {
                        return Err("M4_TEMPLATE_INVALID".into());
                    }
                    id.clone()
                } else {
                    id()
                };
                if let Some(t) = template_id {
                    let template = find(&catalog, "risks", t)?;
                    if template["cycle_id"] != *cycle_id
                        || template["scope"] != *scope
                        || rows.iter().any(|r| {
                            r.kind == "risk" && r.id != key && r.content["templateId"] == *t
                        })
                    {
                        return Err("M4_TEMPLATE_INVALID".into());
                    }
                }
                text(title, 500, true)?;
                text(description, 4000, true)?;
                text(rationale, 4000, true)?;
                one_of(scope, &["assertion", "financial_statements"])?;
                distinct(assertion_ids, 12, scope == "assertion")?;
                if scope == "financial_statements" && !assertion_ids.is_empty() {
                    return Err("M4_RELATION_INVALID".into());
                }
                for v in assertion_ids {
                    find(&catalog, "assertions", v)?;
                }
                distinct(accounts, 50, false)?;
                for v in accounts {
                    if v.len() > 64 || v.trim() != v || v.chars().any(char::is_control) {
                        return Err("M4_RELATION_INVALID".into());
                    }
                }
                if let Some(ds) = dataset_id {
                    let sha:String=db(self.conn.query_row("SELECT sha256 FROM import_dataset WHERE firm_id=? AND mission_id=? AND id=?",params![self.firm_id,mission,ds],|r|r.get(0))).map_err(|_|"BUSINESS_ACCESS_DENIED")?;
                    for account in accounts {
                        let yes:bool=db(self.conn.query_row("SELECT EXISTS(SELECT 1 FROM import_entry WHERE firm_id=? AND mission_id=? AND dataset_id=? AND account=?)",params![self.firm_id,mission,ds,account],|r|r.get(0)))?;
                        if !yes {
                            return Err("M4_ACCOUNT_NOT_FOUND".into());
                        }
                    }
                    content["datasetSha256"] = json!(sha);
                }
                one_of(state, &["draft", "evaluated", "not_applicable"])?;
                for v in [likelihood, impact, residual] {
                    one_of(v, &["not_assessed", "low", "medium", "high"])?;
                }
                if state == "evaluated"
                    && (a == 0
                        || m == 0
                        || significant.is_none()
                        || [likelihood, impact, residual]
                            .iter()
                            .any(|v| v.as_str() == "not_assessed"))
                {
                    return Err("M4_EVALUATION_REQUIRED".into());
                }
                if state == "not_applicable"
                    && (significant.is_some()
                        || [likelihood, impact, residual]
                            .iter()
                            .any(|v| v.as_str() != "not_assessed"))
                {
                    return Err("M4_EVALUATION_REQUIRED".into());
                }
                content["evidence"] =
                    json!(self.planning_evidence(&client, evidence_ids, false)?);
                content["assessmentVersion"] = json!(a);
                content["materialityVersion"] = json!(m);
                content["controlRevision"] = json!(linked_control_rev(&rows, &key));
                ("risk", key)
            }
            MethodChange::Control {
                entity_id,
                template_id,
                title,
                risk_ids,
                owner,
                frequency,
                design,
                effectiveness,
                conclusion,
                evidence_ids,
            } => {
                distinct(risk_ids, 50, true)?;
                let risks = risk_ids
                    .iter()
                    .map(|id| get(&rows, "risk", id))
                    .collect::<Result<Vec<_>>>()?;
                let key = if let Some(id) = entity_id {
                    let old = get(&rows, "control", id)?;
                    if old.content["templateId"] != json!(template_id) {
                        return Err("M4_TEMPLATE_INVALID".into());
                    }
                    id.clone()
                } else {
                    id()
                };
                if let Some(t) = template_id {
                    let x = find(&catalog, "controls", t)?;
                    if !risks.iter().any(|r| {
                        r.content["templateId"]
                            .as_str()
                            .is_some_and(|v| has(&x["risk_ids"], v))
                    }) || rows.iter().any(|r| {
                        r.kind == "control" && r.id != key && r.content["templateId"] == *t
                    }) {
                        return Err("M4_TEMPLATE_INVALID".into());
                    }
                }
                text(title, 500, true)?;
                text(owner, 200, true)?;
                text(frequency, 200, true)?;
                text(conclusion, 4000, true)?;
                one_of(design, &["not_assessed", "adequate", "inadequate"])?;
                one_of(effectiveness, &["not_tested", "effective", "ineffective"])?;
                if effectiveness == "effective" && design != "adequate" {
                    return Err("M4_CONTROL_DESIGN_REQUIRED".into());
                }
                content["evidence"] = json!(self.planning_evidence(
                    &client,
                    evidence_ids,
                    effectiveness != "not_tested" || design != "not_assessed"
                )?);
                ("control", key)
            }
            MethodChange::Question {
                control_id,
                question_id,
                response,
                comment,
                evidence_ids,
            } => {
                let control = get(&rows, "control", control_id)?;
                let template = control.content["templateId"]
                    .as_str()
                    .ok_or("M4_TEMPLATE_INVALID")?;
                let q = find(&catalog, "questions", question_id)?;
                if !has(&q["control_ids"], template) || !has(&q["response_options"], response) {
                    return Err("M4_TEMPLATE_INVALID".into());
                }
                text(comment, 4000, true)?;
                content["evidence"] = json!(self.planning_evidence(
                    &client,
                    evidence_ids,
                    response == "Oui" || response == "Partiellement"
                )?);
                content["controlRevision"] = json!(control.rev);
                ("question", format!("{control_id}:{question_id}"))
            }
            MethodChange::Procedure {
                entity_id,
                template_id,
                title,
                risk_ids,
                assignee_id,
                objective,
                method,
                rationale,
                state,
                dataset_id,
                run_id,
            } => {
                distinct(risk_ids, 50, true)?;
                let risks = risk_ids
                    .iter()
                    .map(|id| get(&rows, "risk", id))
                    .collect::<Result<Vec<_>>>()?;
                let key = if let Some(id) = entity_id {
                    let old = get(&rows, "procedure", id)?;
                    if old.content["templateId"] != json!(template_id) {
                        return Err("M4_TEMPLATE_INVALID".into());
                    }
                    id.clone()
                } else {
                    id()
                };
                if let Some(t) = template_id {
                    let x = find(&catalog, "procedures", t)?;
                    if !risks.iter().any(|r| {
                        r.content["templateId"]
                            .as_str()
                            .is_some_and(|v| has(&x["risk_ids"], v))
                    }) || rows.iter().any(|r| {
                        r.kind == "procedure" && r.id != key && r.content["templateId"] == *t
                    }) {
                        return Err("M4_TEMPLATE_INVALID".into());
                    }
                }
                text(title, 500, true)?;
                text(objective, 4000, true)?;
                text(method, 4000, true)?;
                text(rationale, 4000, true)?;
                one_of(state, &["draft", "planned", "withdrawn"])?;
                self.active_actor(assignee_id)?;
                let assigned:bool=db(self.conn.query_row("SELECT EXISTS(SELECT 1 FROM mission_member mm JOIN actor a ON a.firm_id=mm.firm_id AND a.id=mm.actor_id WHERE mm.firm_id=? AND mm.mission_id=? AND mm.actor_id=? AND a.role<>'read_only' AND a.active=1)",params![self.firm_id,mission,assignee_id],|r|r.get(0)))?;
                if !assigned {
                    return Err("BUSINESS_ACCESS_DENIED".into());
                }
                if state == "planned"
                    && (a == 0
                        || m == 0
                        || risks.iter().any(|r| {
                            r.content["state"] != "evaluated" || !risk_fresh(r, &rows, a, m)
                        }))
                {
                    return Err("M4_EVALUATION_REQUIRED".into());
                }
                if dataset_id.is_some() != run_id.is_some() {
                    return Err("M4_RELATION_INVALID".into());
                }
                if let (Some(ds), Some(run)) = (dataset_id, run_id) {
                    let (kind,version,pop,result,sha):(String,String,String,String,String)=self.conn.query_row("SELECT r.kind,r.rule_version,r.population_sha,r.result_sha,d.sha256 FROM data_run r JOIN import_dataset d ON d.firm_id=r.firm_id AND d.mission_id=r.mission_id AND d.id=r.dataset_id WHERE r.firm_id=? AND r.mission_id=? AND r.dataset_id=? AND r.id=?",params![self.firm_id,mission,ds,run],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).map_err(|_|"BUSINESS_ACCESS_DENIED")?;
                    content["analysisReference"] = json!({"kind":kind,"ruleVersion":version,"populationSha":pop,"resultSha":result,"datasetSha":sha,"interpretation":"Indicateur à examiner, pas une conclusion d'audit"});
                }
                content["riskLinks"] = json!(risks
                    .iter()
                    .map(|r| json!({"id":r.id,"revision":r.rev}))
                    .collect::<Vec<_>>());
                content["assessmentVersion"] = json!(a);
                content["materialityVersion"] = json!(m);
                ("procedure", key)
            }
        };
        if get(&rows, kind, &key).is_err() && rows.len() >= 2000 {
            return Err("M4_RECORD_LIMIT".into());
        }
        let encoded = content.to_string();
        let bytes: usize = rows
            .iter()
            .filter(|r| r.kind != kind || r.id != key)
            .map(|r| r.content.to_string().len())
            .sum();
        if bytes + encoded.len() > 16 * 1024 * 1024 {
            return Err("M4_RECORD_LIMIT".into());
        }
        if encoded.len() > 50000 {
            return Err("BUSINESS_INVALID_FIELD".into());
        }
        let rev = current + 1;
        let tx = db(self.conn.transaction())?;
        db(tx.execute("INSERT INTO m4_record(firm_id,mission_id,revision,kind,entity_id,content_json,created_by) VALUES(?,?,?,?,?,?,?)",params![self.firm_id,mission,rev,kind,key,encoded,self.actor_id]))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "methodology_record_versioned",
            &format!("{kind}:{key}:{rev}"),
        )?;
        db(tx.commit())?;
        Ok(json!({"id":key,"revision":rev}))
    }
}
