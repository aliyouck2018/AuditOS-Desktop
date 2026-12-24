//! M4.1: knowledge of the entity and exact, human-selected materiality.
use super::*;
use serde_json::{json, Value};

const RULE: &str = "materiality-minor-half-up-v1";
const RATE_DENOM: i128 = 1_000_000; // percent with four decimal places
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssessmentInput {
    pub activity: String,
    pub governance: String,
    pub process_summary: String,
    pub information_systems: String,
    pub legal_context: String,
    pub key_changes: String,
    pub evidence_ids: Vec<String>,
    pub state: String,
    pub rationale: String,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MaterialityInput {
    pub base_type: String,
    /// Positive magnitude in currency minor units. Source and sign explained by auditor.
    pub base_minor: String,
    pub global_rate: String,
    pub performance_rate: String,
    pub trivial_rate: String,
    pub rationale: String,
    pub evidence_ids: Vec<String>,
    pub assessment_version: i64,
}
fn amount(s: &str) -> Result<i128> {
    if s.is_empty() || s.len() > 19 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err("M4_AMOUNT_INVALID".into());
    }
    let n = s.parse::<i128>().map_err(|_| "M4_AMOUNT_INVALID")?;
    if n <= 0 || n > i64::MAX as i128 {
        return Err("M4_AMOUNT_INVALID".into());
    }
    Ok(n)
}
fn rate(s: &str) -> Result<i128> {
    let (whole, fraction) = s.split_once('.').unwrap_or((s, ""));
    if whole.is_empty()
        || whole.len() > 3
        || fraction.len() > 4
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || !fraction.bytes().all(|b| b.is_ascii_digit())
        || (s.contains('.') && fraction.is_empty())
    {
        return Err("M4_RATE_INVALID".into());
    }
    let whole = whole.parse::<i128>().map_err(|_| "M4_RATE_INVALID")?;
    let part = if fraction.is_empty() {
        0
    } else {
        fraction.parse::<i128>().map_err(|_| "M4_RATE_INVALID")?
            * 10_i128.pow(4 - fraction.len() as u32)
    };
    let n = whole * 10_000 + part;
    if n > RATE_DENOM {
        return Err("M4_RATE_INVALID".into());
    }
    Ok(n)
}
fn threshold(base: i128, r: i128) -> i128 {
    (base * r + RATE_DENOM / 2) / RATE_DENOM
}
pub(crate) fn calculate(input: &MaterialityInput) -> Result<(i128, i128, i128)> {
    let b = amount(&input.base_minor)?;
    let g = rate(&input.global_rate)?;
    let p = rate(&input.performance_rate)?;
    let t = rate(&input.trivial_rate)?;
    if g == 0 || p == 0 || t > p {
        return Err("M4_RATE_INVALID".into());
    }
    let global = threshold(b, g);
    let performance = threshold(global, p);
    let trivial = threshold(global, t);
    if global == 0 || performance == 0 || performance > global || trivial > performance {
        return Err("M4_THRESHOLD_INVALID".into());
    }
    Ok((global, performance, trivial))
}
impl Repository {
    pub(super) fn planning_scope(&self, mission: &str, mutate: bool) -> Result<(String, String)> {
        self.member(mission)?;
        if mutate {
            self.write()?;
        }
        let (state, pack, currency, client): (String, String, String, String) =
            db(self.conn.query_row(
                "SELECT state,pack,currency,client_id FROM mission WHERE firm_id=? AND id=?",
                params![self.firm_id, mission],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            ))?;
        if state != "active" {
            return Err("BUSINESS_MISSION_NOT_ACTIVE".into());
        }
        if pack != "syscohada" {
            return Err("M4_PACK_NOT_SUPPORTED".into());
        }
        Ok((currency, client))
    }
    // All references must be immutable documents belonging to THIS mission's client.
    pub(super) fn planning_evidence(
        &self,
        client: &str,
        ids: &[String],
        required: bool,
    ) -> Result<Vec<Value>> {
        if ids.len() > 30
            || (required && ids.is_empty())
            || ids.iter().collect::<std::collections::HashSet<_>>().len() != ids.len()
        {
            return Err("M4_EVIDENCE_REQUIRED".into());
        }
        let mut out = Vec::new();
        for item in ids {
            let record: Option<(String,String,i64)>=db(self.conn.query_row(
                "SELECT file_name,sha256,version FROM permanent_document WHERE firm_id=? AND client_id=? AND id=?",
                params![self.firm_id,client,item],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional())?;
            let (name, sha, version) = record.ok_or("M4_EVIDENCE_SCOPE")?;
            out.push(json!({"id":item,"fileName":name,"sha256":sha,"version":version}));
        }
        Ok(out)
    }
    pub(super) fn planning_version(&self, mission: &str, table: &str) -> Result<i64> {
        let query=match table {
            "entity_assessment"=>"SELECT COALESCE(MAX(version),0) FROM entity_assessment WHERE firm_id=? AND mission_id=?",
            "materiality_version"=>"SELECT COALESCE(MAX(version),0) FROM materiality_version WHERE firm_id=? AND mission_id=?",
            _=>return Err("M4_INVALID_TABLE".into()),
        };
        db(self
            .conn
            .query_row(query, params![self.firm_id, mission], |r| r.get(0)))
    }
    fn planning_history(&self, mission: &str, table: &str) -> Result<Vec<Value>> {
        let query=match table{
            "entity_assessment"=>"SELECT version,content_json,created_by,created_at FROM entity_assessment WHERE firm_id=? AND mission_id=? ORDER BY version DESC",
            "materiality_version"=>"SELECT version,content_json,created_by,created_at FROM materiality_version WHERE firm_id=? AND mission_id=? ORDER BY version DESC",
            _=>return Err("M4_INVALID_TABLE".into()),
        };
        let mut q = db(self.conn.prepare(query))?;
        let rows = db(q.query_map(params![self.firm_id, mission], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        }))?;
        let mut out = Vec::new();
        for row in rows {
            let (v, content, actor, at) = db(row)?;
            let content: Value = serde_json::from_str(&content).map_err(|_| "M4_DATA_INTEGRITY")?;
            out.push(json!({"version":v,"content":content,"authorId":actor,"createdAt":at}));
        }
        Ok(out)
    }
    pub fn planning_detail(&self, mission: &str) -> Result<Value> {
        let (currency, client) = self.planning_scope(mission, false)?;
        let knowledge = self.planning_history(mission, "entity_assessment")?;
        let materiality = self.planning_history(mission, "materiality_version")?;
        let latest = knowledge.first().and_then(|v| v["version"].as_i64());
        let stale = materiality
            .first()
            .is_some_and(|v| v["content"]["assessmentVersion"].as_i64() != latest);
        Ok(
            json!({"currency":currency,"clientId":client,"assessments":knowledge,"materiality":materiality,"materialityStale":stale,"ruleVersion":RULE,"status":"human_decision_required"}),
        )
    }
    pub fn save_assessment(
        &mut self,
        mission: &str,
        expected: i64,
        mut input: AssessmentInput,
    ) -> Result<Value> {
        let (_, client) = self.planning_scope(mission, true)?;
        let actual = self.planning_version(mission, "entity_assessment")?;
        if expected != actual {
            return Err("M4_VERSION_CONFLICT".into());
        }
        if actual >= 100 {
            return Err("M4_VERSION_LIMIT".into());
        }
        if !["draft", "documented"].contains(&input.state.as_str()) {
            return Err("BUSINESS_INVALID_FIELD".into());
        }
        let complete = input.state == "documented";
        input.activity = text(&input.activity, 4000, complete)?;
        input.governance = text(&input.governance, 4000, complete)?;
        input.process_summary = text(&input.process_summary, 4000, complete)?;
        input.information_systems = text(&input.information_systems, 4000, complete)?;
        input.legal_context = text(&input.legal_context, 4000, complete)?;
        input.key_changes = text(&input.key_changes, 4000, complete)?;
        input.rationale = text(&input.rationale, 4000, true)?;
        let evidence = self.planning_evidence(&client, &input.evidence_ids, complete)?;
        let mut content = serde_json::to_value(&input).map_err(|_| "M4_DATA_INTEGRITY")?;
        content["evidence"] = json!(evidence);
        let v = actual + 1;
        let tx = db(self.conn.transaction())?;
        db(tx.execute("INSERT INTO entity_assessment(firm_id,mission_id,version,content_json,state,created_by) VALUES(?,?,?,?,?,?)",params![self.firm_id,mission,v,content.to_string(),input.state,self.actor_id]))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "entity_assessment_saved",
            &format!("{mission}:assessment:{v}"),
        )?;
        db(tx.commit())?;
        self.planning_detail(mission)
    }
    pub fn save_materiality(
        &mut self,
        mission: &str,
        expected: i64,
        mut input: MaterialityInput,
    ) -> Result<Value> {
        let (currency, client) = self.planning_scope(mission, true)?;
        let actual = self.planning_version(mission, "materiality_version")?;
        if actual != expected {
            return Err("M4_VERSION_CONFLICT".into());
        }
        if actual >= 100 {
            return Err("M4_VERSION_LIMIT".into());
        }
        let knowledge:Option<(i64,String)>=db(self.conn.query_row("SELECT version,state FROM entity_assessment WHERE firm_id=? AND mission_id=? ORDER BY version DESC LIMIT 1",params![self.firm_id,mission],|r|Ok((r.get(0)?,r.get(1)?))).optional())?;
        if knowledge != Some((input.assessment_version, "documented".into())) {
            return Err("M4_ASSESSMENT_REQUIRED".into());
        }
        if ![
            "revenue",
            "assets",
            "profit_before_tax",
            "equity",
            "expenses",
            "other",
        ]
        .contains(&input.base_type.as_str())
        {
            return Err("BUSINESS_INVALID_FIELD".into());
        }
        input.rationale = text(&input.rationale, 4000, true)?;
        let evidence = self.planning_evidence(&client, &input.evidence_ids, true)?;
        let (g, p, t) = calculate(&input)?;
        let mut content = serde_json::to_value(&input).map_err(|_| "M4_DATA_INTEGRITY")?;
        content["currency"] = json!(currency);
        content["globalMinor"] = json!(g.to_string());
        content["performanceMinor"] = json!(p.to_string());
        content["trivialMinor"] = json!(t.to_string());
        content["ruleVersion"] = json!(RULE);
        content["evidence"] = json!(evidence);
        content["status"] = json!("documented_not_independently_reviewed");
        let v = actual + 1;
        let tx = db(self.conn.transaction())?;
        db(tx.execute("INSERT INTO materiality_version(firm_id,mission_id,version,assessment_version,content_json,created_by) VALUES(?,?,?,?,?,?)",params![self.firm_id,mission,v,input.assessment_version,content.to_string(),self.actor_id]))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "materiality_saved",
            &format!("{mission}:materiality:{v}"),
        )?;
        db(tx.commit())?;
        self.planning_detail(mission)
    }
}
