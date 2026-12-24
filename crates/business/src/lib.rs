//! M2 local business engine. No frontend-supplied identity or filesystem path.
use auditos_foundation::{ensure_pack, Edition, Pack, Profile};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;
use zeroize::Zeroizing;
mod comparison;
mod documents;
mod imports;
mod jobs;
mod letters;
pub mod sidecar;
mod methodology;
mod planning;
pub use documents::{Document, DocumentContent, DocumentInput, PermanentVersion};
pub use imports::{AnalyticsSpec, ImportFormat, ImportSource, ImportSpec, ReferenceSpec};
pub use jobs::{with_job, JobControl};
pub use letters::LetterInput;
pub use methodology::MethodChange;
pub use planning::{AssessmentInput, MaterialityInput};
mod service;
pub use service::{LocalService, Request};

type Result<T> = std::result::Result<T, String>;
fn db<T>(r: rusqlite::Result<T>) -> Result<T> {
    r.map_err(|e| match e {
        rusqlite::Error::SqliteFailure(ref x, _)
            if x.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            "BUSINESS_CONSTRAINT".into()
        }
        _ => "BUSINESS_DB_ERROR".into(),
    })
}
fn id() -> String {
    Uuid::new_v4().to_string()
}
fn text(s: &str, max: usize, required: bool) -> Result<String> {
    let s = s.trim();
    if (required && s.is_empty()) || s.chars().count() > max || s.chars().any(|c| c == '\0') {
        return Err("BUSINESS_INVALID_FIELD".into());
    }
    Ok(s.into())
}
fn date(s: &str) -> Result<String> {
    let b = s.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || b.iter()
            .enumerate()
            .any(|(i, v)| i != 4 && i != 7 && !v.is_ascii_digit())
    {
        return Err("BUSINESS_INVALID_DATE".into());
    }
    let y: u32 = s[0..4].parse().unwrap();
    let m: usize = s[5..7].parse().unwrap();
    let d: u32 = s[8..10].parse().unwrap();
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = [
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
    ];
    if !(1900..=9999).contains(&y) || !(1..=12).contains(&m) || d == 0 || d > days[m - 1] {
        return Err("BUSINESS_INVALID_DATE".into());
    }
    Ok(s.into())
}
fn country_currency(country: &str) -> Option<&'static str> {
    match country {
        "CM" | "CG" | "GA" | "TD" | "CF" | "GQ" => Some("XAF"),
        "CI" | "SN" | "BJ" | "TG" | "BF" | "ML" | "NE" | "GW" => Some("XOF"),
        "CD" => Some("CDF"),
        "GN" => Some("GNF"),
        "KM" => Some("KMF"),
        _ => None,
    }
}
pub fn derive_key(master: &[u8; 32]) -> Zeroizing<[u8; 32]> {
    let mut out = Zeroizing::new([0u8; 32]);
    hkdf::Hkdf::<sha2::Sha256>::new(Some(b"AuditOS local storage key derivation v1"), master)
        .expand(b"business-sqlcipher-v1", out.as_mut())
        .expect("fixed HKDF length");
    out
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClientInput {
    pub code: String,
    pub name: String,
    pub identifier: String,
    pub jurisdiction: String,
    pub sector: String,
    pub notes: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    pub id: String,
    pub code: String,
    pub name: String,
    pub identifier: String,
    pub jurisdiction: String,
    pub sector: String,
    pub permanent_version: i64,
    pub notes: String,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MissionInput {
    pub client_id: String,
    pub reference: String,
    pub mission_type: String,
    pub mandate: String,
    pub period_start: String,
    pub period_end: String,
    pub currency: String,
    pub pack: Pack,
    pub due_date: String,
    pub lead_actor_id: String,
    pub member_ids: Vec<String>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mission {
    pub id: String,
    pub client_id: String,
    pub client_name: String,
    pub reference: String,
    pub mission_type: String,
    pub mandate: String,
    pub period_start: String,
    pub period_end: String,
    pub currency: String,
    pub pack: String,
    pub state: String,
    pub due_date: String,
    pub lead_actor_id: String,
    pub pack_version: String,
    pub methodology_version: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Actor {
    pub id: String,
    pub name: String,
    pub role: String,
    pub active: bool,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DecisionInput {
    pub independence: String,
    pub conflict: String,
    pub decision: String,
    pub rationale: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Decision {
    pub independence: String,
    pub conflict: String,
    pub decision: String,
    pub rationale: String,
    pub reviewer_actor_id: String,
    pub decided_at: String,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TaskInput {
    pub title: String,
    pub due_date: String,
    pub assignee_id: String,
    pub estimated_minutes: i64,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    pub due_date: String,
    pub assignee_id: String,
    pub estimated_minutes: i64,
    pub status: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub seq: i64,
    pub action: String,
    pub target_id: String,
    pub mission_id: Option<String>,
    pub actor_id: String,
    pub occurred_at: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub clients: Vec<Client>,
    pub missions: Vec<Mission>,
    pub actors: Vec<Actor>,
    pub local_actor_id: String,
    pub cipher_version: String,
}

pub struct Repository {
    conn: Connection,
    firm_id: String,
    actor_id: String,
    edition: Edition,
    cipher_version: String,
}
impl Repository {
    // Legacy fixture helper only. Production must choose explicit open or create.
    #[cfg(test)]
    pub fn open(path: &Path, key: &[u8; 32], profile: &Profile) -> Result<Self> {
        if path.try_exists().map_err(|_| "BUSINESS_PATH_ERROR")? {
            Self::open_existing(path, key, profile, None)
        } else {
            Self::create(path, key, profile, &id())
        }
    }
    fn open_existing(
        path: &Path,
        key: &[u8; 32],
        profile: &Profile,
        expected: Option<&str>,
    ) -> Result<Self> {
        Self::open_inner(path, key, profile, expected, false)
    }
    fn create(path: &Path, key: &[u8; 32], profile: &Profile, identity: &str) -> Result<Self> {
        Self::open_inner(path, key, profile, Some(identity), true)
    }
    fn open_inner(
        path: &Path,
        key: &[u8; 32],
        profile: &Profile,
        expected: Option<&str>,
        create: bool,
    ) -> Result<Self> {
        if profile.role != "local_admin" || profile.cabinet.mode != auditos_foundation::Mode::Local
        {
            return Err("BUSINESS_ACCESS_DENIED".into());
        }
        let exists = path.try_exists().map_err(|_| "BUSINESS_PATH_ERROR")?;
        if !create && !exists {
            return Err("BUSINESS_DATABASE_MISSING".into());
        }
        if create && exists {
            return Err("BUSINESS_DATABASE_EXISTS".into());
        }
        // Reserve the path without overwriting; SQLite itself never uses CREATE here.
        if create {
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .map_err(|_| "BUSINESS_DATABASE_EXISTS_OR_WRITE_FAILED")?;
        }
        let mut conn = db(Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE,
        ))?;
        let key_pragma = Zeroizing::new(format!("PRAGMA key = \"x'{}'\";", hex::encode(key)));
        db(conn.execute_batch(&key_pragma))?;
        let cipher_version: String = conn
            .query_row("PRAGMA cipher_version", [], |r| r.get(0))
            .map_err(|_| "SQLCIPHER_REQUIRED")?;
        if cipher_version.is_empty() {
            return Err("SQLCIPHER_REQUIRED".into());
        }
        // Force authenticated page read before any DDL; no fallback/no overwrite.
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| {
            r.get::<_, i64>(0)
        })
        .map_err(|_| "BUSINESS_DB_AUTHENTICATION_FAILED")?;
        db(conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=DELETE; PRAGMA temp_store=MEMORY; PRAGMA secure_delete=ON; PRAGMA cipher_memory_security=ON;"))?;
        let version: i64 = db(conn.query_row("PRAGMA user_version", [], |r| r.get(0)))?;
        if version == 0 {
            if !create {
                return Err("BUSINESS_SCHEMA_UNKNOWN".into());
            }
            let tx = db(conn.transaction())?;
            db(tx.execute_batch(include_str!("../migrations/001_initial.sql")))?;
            let firm = expected.ok_or("BUSINESS_BINDING_MISMATCH")?.to_string();
            let actor = id();
            db(tx.execute(
                "INSERT INTO firm VALUES(?,?,?,?,?)",
                params![
                    firm,
                    profile.cabinet.name,
                    profile.cabinet.country,
                    profile.cabinet.currency,
                    profile.cabinet.actor
                ],
            ))?;
            db(tx.execute(
                "INSERT INTO actor VALUES(?,?,?,'local_admin',1)",
                params![actor, firm, profile.cabinet.actor],
            ))?;
            Self::event(&tx, &firm, &actor, None, "firm_initialized", &firm)?;
            db(tx.execute_batch(include_str!("../migrations/002_documents.sql")))?;
            db(tx.execute_batch(include_str!("../migrations/003_imports.sql")))?;
            db(tx.execute_batch(include_str!("../migrations/004_analysis.sql")))?;
            if version < 5 {
                db(tx.execute_batch(include_str!("../migrations/005_stream_import.sql")))?;
            }
            db(tx.execute_batch(include_str!("../migrations/006_csv_provenance.sql")))?;
            db(tx.execute_batch(include_str!("../migrations/007_planning.sql")))?;
            db(tx.execute_batch(include_str!("../migrations/008_methodology.sql")))?;
            db(tx.execute_batch(include_str!("../migrations/009_letters.sql")))?;
            db(tx.execute_batch("PRAGMA user_version=9;"))?;
            db(tx.commit())?;
        } else if version != 1
            && version != 2
            && version != 3
            && version != 4
            && version != 5
            && version != 6
            && version != 7
            && version != 8
            && version != 9
        {
            return Err("BUSINESS_SCHEMA_UNSUPPORTED".into());
        }
        let count: i64 = db(conn.query_row("SELECT count(*) FROM firm", [], |r| r.get(0)))?;
        if count != 1 {
            return Err("BUSINESS_PROFILE_MISMATCH".into());
        }
        let (firm_id,actor_id):(String,String)=conn.query_row("SELECT f.id,a.id FROM firm f JOIN actor a ON a.firm_id=f.id WHERE f.legal_name=? AND f.country=? AND f.currency=? AND f.profile_actor=? AND a.role='local_admin' AND a.active=1 AND a.display_name=f.profile_actor",params![profile.cabinet.name,profile.cabinet.country,profile.cabinet.currency,profile.cabinet.actor],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|_|"BUSINESS_PROFILE_MISMATCH")?;
        if expected.is_some_and(|id| id != firm_id) {
            return Err("BUSINESS_BINDING_MISMATCH".into());
        }
        if (1..=8).contains(&version) {
            let tx = db(conn.transaction())?;
            if version == 1 {
                db(tx.execute_batch(include_str!("../migrations/002_documents.sql")))?;
            }
            if version < 3 {
                db(tx.execute_batch(include_str!("../migrations/003_imports.sql")))?;
            }
            if version < 4 {
                db(tx.execute_batch(include_str!("../migrations/004_analysis.sql")))?;
            }
            if version < 5 {
                db(tx.execute_batch(include_str!("../migrations/005_stream_import.sql")))?;
            }
            if version < 6 {
                db(tx.execute_batch(include_str!("../migrations/006_csv_provenance.sql")))?;
            }
            if version < 7 {
                db(tx.execute_batch(include_str!("../migrations/007_planning.sql")))?;
            }
            if version < 8 {
                db(tx.execute_batch(include_str!("../migrations/008_methodology.sql")))?;
            }
            db(tx.execute_batch(include_str!("../migrations/009_letters.sql")))?;
            db(tx.execute_batch("PRAGMA user_version=9;"))?;
            db(tx.commit())?;
        }
        db(conn.execute("DELETE FROM import_stage WHERE firm_id=?", [&firm_id]))?;
        Ok(Self {
            conn,
            firm_id,
            actor_id,
            edition: profile.edition.clone(),
            cipher_version,
        })
    }
    fn event(
        tx: &Transaction<'_>,
        firm: &str,
        actor: &str,
        mission: Option<&str>,
        action: &str,
        target: &str,
    ) -> Result<()> {
        db(tx.execute("INSERT INTO audit_event(id,firm_id,actor_id,mission_id,action,target_id) VALUES(?,?,?,?,?,?)",params![id(),firm,actor,mission,action,target]))?;
        Ok(())
    }
    fn role(&self) -> Result<String> {
        self.conn
            .query_row(
                "SELECT role FROM actor WHERE firm_id=? AND id=? AND active=1",
                params![self.firm_id, self.actor_id],
                |r| r.get(0),
            )
            .map_err(|_| "BUSINESS_ACCESS_DENIED".into())
    }
    fn write(&self) -> Result<()> {
        if self.role()? == "local_admin" {
            Ok(())
        } else {
            Err("BUSINESS_ACCESS_DENIED".into())
        }
    }
    fn member(&self, mission: &str) -> Result<()> {
        self.role()?;
        let yes:bool=db(self.conn.query_row("SELECT EXISTS(SELECT 1 FROM mission_member WHERE firm_id=? AND mission_id=? AND actor_id=?)",params![self.firm_id,mission,self.actor_id],|r|r.get(0)))?;
        if yes {
            Ok(())
        } else {
            Err("BUSINESS_ACCESS_DENIED".into())
        }
    }
    fn active_actor(&self, actor: &str) -> Result<()> {
        let yes: bool = db(self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM actor WHERE firm_id=? AND id=? AND active=1)",
            params![self.firm_id, actor],
            |r| r.get(0),
        ))?;
        if yes {
            Ok(())
        } else {
            Err("BUSINESS_ACTOR_INVALID".into())
        }
    }
    pub fn add_client(&mut self, input: ClientInput) -> Result<String> {
        self.write()?;
        self.registry_room("client")?;
        let code = text(&input.code, 40, true)?;
        let name = text(&input.name, 180, true)?;
        let identifier = text(&input.identifier, 100, false)?;
        let sector = text(&input.sector, 100, true)?;
        let notes = text(&input.notes, 4000, false)?;
        country_currency(&input.jurisdiction).ok_or("BUSINESS_COUNTRY_INVALID")?;
        let c = id();
        let pf = id();
        let tx = db(self.conn.transaction())?;
        db(tx.execute("INSERT INTO client(id,firm_id,client_code,legal_name,identifier,jurisdiction,sector,created_by) VALUES(?,?,?,?,?,?,?,?)",params![c,self.firm_id,code,name,identifier,input.jurisdiction,sector,self.actor_id]))?;
        db(tx.execute("INSERT INTO permanent_file(id,firm_id,client_id,version,notes,created_by) VALUES(?,?,?,1,?,?)",params![pf,self.firm_id,c,notes,self.actor_id]))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            None,
            "client_created",
            &c,
        )?;
        db(tx.commit())?;
        Ok(c)
    }
    pub fn add_permanent_version(&mut self, client: &str, notes: &str) -> Result<i64> {
        self.write()?;
        let notes = text(notes, 4000, true)?;
        let tx = db(self.conn.transaction())?;
        let prev: Option<i64> = db(tx.query_row(
            "SELECT max(version) FROM permanent_file WHERE firm_id=? AND client_id=?",
            params![self.firm_id, client],
            |r| r.get(0),
        ))?;
        let ver = prev.ok_or("BUSINESS_ACCESS_DENIED")? + 1;
        let new = id();
        db(tx.execute("INSERT INTO permanent_file(id,firm_id,client_id,version,notes,created_by) VALUES(?,?,?,?,?,?)",params![new,self.firm_id,client,ver,notes,self.actor_id]))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            None,
            "permanent_file_versioned",
            &new,
        )?;
        db(tx.commit())?;
        Ok(ver)
    }
    pub fn add_actor(&mut self, name: &str, role: &str) -> Result<String> {
        self.write()?;
        self.registry_room("actor")?;
        let name = text(name, 120, true)?;
        if !["associate", "manager", "auditor", "read_only"].contains(&role) {
            return Err("BUSINESS_ROLE_INVALID".into());
        }
        let actor = id();
        let tx = db(self.conn.transaction())?;
        db(tx.execute(
            "INSERT INTO actor VALUES(?,?,?,?,1)",
            params![actor, self.firm_id, name, role],
        ))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            None,
            "actor_registered",
            &actor,
        )?;
        db(tx.commit())?;
        Ok(actor)
    }
    pub fn create_mission(&mut self, input: MissionInput) -> Result<String> {
        self.write()?;
        self.registry_room("mission")?;
        ensure_pack(&self.edition, &input.pack)?;
        let reference = text(&input.reference, 60, true)?;
        let mandate = text(&input.mandate, 100, true)?;
        if !["cac", "contractual"].contains(&input.mission_type.as_str()) {
            return Err("BUSINESS_MISSION_TYPE_INVALID".into());
        }
        let start = date(&input.period_start)?;
        let end = date(&input.period_end)?;
        let due = date(&input.due_date)?;
        if start > end || end > due {
            return Err("BUSINESS_PERIOD_INVALID".into());
        }
        let jurisdiction: String = self
            .conn
            .query_row(
                "SELECT jurisdiction FROM client WHERE firm_id=? AND id=?",
                params![self.firm_id, input.client_id],
                |r| r.get(0),
            )
            .map_err(|_| "BUSINESS_ACCESS_DENIED")?;
        if country_currency(&jurisdiction) != Some(input.currency.as_str()) {
            return Err("BUSINESS_CURRENCY_INVALID".into());
        }
        if input.member_ids.len() > 100 {
            return Err("BUSINESS_INVALID_FIELD".into());
        }
        self.active_actor(&input.lead_actor_id)?;
        let lead_role: String = db(self.conn.query_row(
            "SELECT role FROM actor WHERE firm_id=? AND id=?",
            params![self.firm_id, input.lead_actor_id],
            |r| r.get(0),
        ))?;
        if !["local_admin", "associate", "manager"].contains(&lead_role.as_str()) {
            return Err("BUSINESS_ROLE_INVALID".into());
        }
        let mut members = input.member_ids.clone();
        members.push(self.actor_id.clone());
        members.push(input.lead_actor_id.clone());
        members.sort();
        members.dedup();
        for actor in &members {
            self.active_actor(actor)?
        }
        let pack = match input.pack {
            Pack::Syscohada => "syscohada",
            Pack::Banking => "banking",
            Pack::Insurance => "insurance",
        };
        let m = id();
        let tx = db(self.conn.transaction())?;
        db(tx.execute("INSERT INTO mission(id,firm_id,client_id,mission_ref,mission_type,mandate,period_start,period_end,currency,pack,pack_version,methodology_version,state,due_date,lead_actor_id) VALUES(?,?,?,?,?,?,?,?,?,?, '0.1.0-draft','0.1.0-draft','draft',?,?)",params![m,self.firm_id,input.client_id,reference,input.mission_type,mandate,start,end,input.currency,pack,due,input.lead_actor_id]))?;
        for actor in members {
            db(tx.execute(
                "INSERT INTO mission_member VALUES(?,?,?)",
                params![self.firm_id, m, actor],
            ))?;
        }
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(&m),
            "mission_created",
            &m,
        )?;
        db(tx.commit())?;
        Ok(m)
    }
    pub fn decide(&mut self, mission: &str, input: DecisionInput) -> Result<()> {
        self.write()?;
        self.member(mission)?;
        let rationale = text(&input.rationale, 4000, true)?;
        if !["clear", "issue"].contains(&input.independence.as_str())
            || !["clear", "issue"].contains(&input.conflict.as_str())
            || !["accept", "decline"].contains(&input.decision.as_str())
        {
            return Err("BUSINESS_DECISION_INVALID".into());
        }
        if input.decision == "accept"
            && (input.independence != "clear" || input.conflict != "clear")
        {
            return Err("BUSINESS_ACCEPTANCE_BLOCKED".into());
        }
        let tx = db(self.conn.transaction())?;
        let state: String = db(tx.query_row(
            "SELECT state FROM mission WHERE firm_id=? AND id=?",
            params![self.firm_id, mission],
            |r| r.get(0),
        ))?;
        if state != "draft" {
            return Err("BUSINESS_MISSION_NOT_DRAFT".into());
        }
        let decision = id();
        let new_state = if input.decision == "accept" {
            "active"
        } else {
            "declined"
        };
        db(tx.execute("INSERT INTO acceptance_decision(id,firm_id,mission_id,version,independence,conflict,decision,rationale,reviewer_actor_id) VALUES(?,?,?,1,?,?,?,?,?)",params![decision,self.firm_id,mission,input.independence,input.conflict,input.decision,rationale,self.actor_id]))?;
        db(tx.execute(
            "UPDATE mission SET state=? WHERE firm_id=? AND id=?",
            params![new_state, self.firm_id, mission],
        ))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "acceptance_recorded",
            &decision,
        )?;
        db(tx.commit())?;
        Ok(())
    }
    pub fn decision(&self, mission: &str) -> Result<Option<Decision>> {
        self.member(mission)?;
        db(self.conn.query_row("SELECT independence,conflict,decision,rationale,reviewer_actor_id,decided_at FROM acceptance_decision WHERE firm_id=? AND mission_id=? ORDER BY version DESC LIMIT 1",params![self.firm_id,mission],|r|Ok(Decision{independence:r.get(0)?,conflict:r.get(1)?,decision:r.get(2)?,rationale:r.get(3)?,reviewer_actor_id:r.get(4)?,decided_at:r.get(5)?})).optional())
    }
    pub fn add_task(&mut self, mission: &str, input: TaskInput) -> Result<String> {
        self.write()?;
        self.member(mission)?;
        let title = text(&input.title, 180, true)?;
        let due = date(&input.due_date)?;
        if !(0..=600000).contains(&input.estimated_minutes) {
            return Err("BUSINESS_BUDGET_INVALID".into());
        }
        self.active_actor(&input.assignee_id)?;
        let (state, deadline): (String, String) = db(self.conn.query_row(
            "SELECT state,due_date FROM mission WHERE firm_id=? AND id=?",
            params![self.firm_id, mission],
            |r| Ok((r.get(0)?, r.get(1)?)),
        ))?;
        if state != "active" {
            return Err("BUSINESS_MISSION_NOT_ACTIVE".into());
        }
        if due > deadline {
            return Err("BUSINESS_PERIOD_INVALID".into());
        }
        let task = id();
        let tx = db(self.conn.transaction())?;
        db(tx.execute(
            "INSERT INTO planning_task VALUES(?,?,?,?,?,?,?,'todo')",
            params![
                task,
                self.firm_id,
                mission,
                title,
                due,
                input.assignee_id,
                input.estimated_minutes
            ],
        ))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "task_created",
            &task,
        )?;
        db(tx.commit())?;
        Ok(task)
    }
    pub fn complete_task(&mut self, mission: &str, task: &str) -> Result<()> {
        self.write()?;
        self.member(mission)?;
        let tx = db(self.conn.transaction())?;
        let n=db(tx.execute("UPDATE planning_task SET status='done' WHERE firm_id=? AND mission_id=? AND id=? AND status='todo' AND EXISTS(SELECT 1 FROM mission WHERE firm_id=? AND id=? AND state='active')",params![self.firm_id,mission,task,self.firm_id,mission]))?;
        if n != 1 {
            return Err("BUSINESS_TASK_NOT_EDITABLE".into());
        }
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "task_completed",
            task,
        )?;
        db(tx.commit())?;
        Ok(())
    }
    pub fn tasks(&self, mission: &str) -> Result<Vec<Task>> {
        self.member(mission)?;
        let mut stmt=db(self.conn.prepare("SELECT id,title,due_date,assignee_id,estimated_minutes,status FROM planning_task WHERE firm_id=? AND mission_id=? ORDER BY due_date,id"))?;
        let rows = db(stmt.query_map(params![self.firm_id, mission], |r| {
            Ok(Task {
                id: r.get(0)?,
                title: r.get(1)?,
                due_date: r.get(2)?,
                assignee_id: r.get(3)?,
                estimated_minutes: r.get(4)?,
                status: r.get(5)?,
            })
        }))?;
        db(rows.collect())
    }
    fn registry_room(&self, table: &str) -> Result<()> {
        // Only invoked with fixed internal table names.
        let n: i64 = db(self.conn.query_row(
            &format!("SELECT count(*) FROM {table} WHERE firm_id=?"),
            [&self.firm_id],
            |r| r.get(0),
        ))?;
        if n >= 2000 {
            return Err("BUSINESS_REGISTRY_LIMIT".into());
        }
        Ok(())
    }
    pub fn snapshot(&self) -> Result<Snapshot> {
        // Cabinet-wide registry is restricted to the local owner for M2.
        self.write()?;
        for table in ["client", "mission", "actor"] {
            // Table names are a fixed internal allowlist, not IPC data.
            let n: i64 = db(self.conn.query_row(
                &format!("SELECT count(*) FROM {table} WHERE firm_id=?"),
                [&self.firm_id],
                |r| r.get(0),
            ))?;
            if n > 2000 {
                return Err("BUSINESS_REGISTRY_LIMIT".into());
            }
        }
        let mut s=db(self.conn.prepare("SELECT c.id,c.client_code,c.legal_name,c.identifier,c.jurisdiction,c.sector,p.version,p.notes FROM client c JOIN permanent_file p ON c.firm_id=p.firm_id AND c.id=p.client_id WHERE c.firm_id=? AND p.version=(SELECT max(p2.version) FROM permanent_file p2 WHERE p2.firm_id=c.firm_id AND p2.client_id=c.id) ORDER BY c.legal_name,c.id"))?;
        let clients = db(db(s.query_map([&self.firm_id], |r| {
            Ok(Client {
                id: r.get(0)?,
                code: r.get(1)?,
                name: r.get(2)?,
                identifier: r.get(3)?,
                jurisdiction: r.get(4)?,
                sector: r.get(5)?,
                permanent_version: r.get(6)?,
                notes: r.get(7)?,
            })
        }))?
        .collect())?;
        let mut s=db(self.conn.prepare("SELECT m.id,m.client_id,c.legal_name,m.mission_ref,m.mission_type,m.mandate,m.period_start,m.period_end,m.currency,m.pack,m.state,m.due_date,m.lead_actor_id,COALESCE(b.pack_version,m.pack_version),COALESCE(b.pack_version,'non épinglé') FROM mission m LEFT JOIN m4_binding b ON b.firm_id=m.firm_id AND b.mission_id=m.id JOIN client c ON c.firm_id=m.firm_id AND c.id=m.client_id JOIN mission_member mm ON mm.firm_id=m.firm_id AND mm.mission_id=m.id WHERE m.firm_id=? AND mm.actor_id=? ORDER BY m.period_end DESC,m.mission_ref"))?;
        let missions = db(db(s.query_map(params![self.firm_id, self.actor_id], |r| {
            Ok(Mission {
                id: r.get(0)?,
                client_id: r.get(1)?,
                client_name: r.get(2)?,
                reference: r.get(3)?,
                mission_type: r.get(4)?,
                mandate: r.get(5)?,
                period_start: r.get(6)?,
                period_end: r.get(7)?,
                currency: r.get(8)?,
                pack: r.get(9)?,
                state: r.get(10)?,
                due_date: r.get(11)?,
                lead_actor_id: r.get(12)?,
                pack_version: r.get(13)?,
                methodology_version: r.get(14)?,
            })
        }))?
        .collect())?;
        let mut s = db(self.conn.prepare(
            "SELECT id,display_name,role,active FROM actor WHERE firm_id=? ORDER BY display_name",
        ))?;
        let actors = db(db(s.query_map([&self.firm_id], |r| {
            Ok(Actor {
                id: r.get(0)?,
                name: r.get(1)?,
                role: r.get(2)?,
                active: r.get(3)?,
            })
        }))?
        .collect())?;
        Ok(Snapshot {
            clients,
            missions,
            actors,
            local_actor_id: self.actor_id.clone(),
            cipher_version: self.cipher_version.clone(),
        })
    }
    pub fn members(&self, mission: &str) -> Result<Vec<Actor>> {
        self.member(mission)?;
        let mut q=db(self.conn.prepare("SELECT a.id,a.display_name,a.role,a.active FROM actor a JOIN mission_member mm ON mm.firm_id=a.firm_id AND mm.actor_id=a.id WHERE mm.firm_id=? AND mm.mission_id=? ORDER BY a.display_name"))?;
        let rows = db(q.query_map(params![self.firm_id, mission], |r| {
            Ok(Actor {
                id: r.get(0)?,
                name: r.get(1)?,
                role: r.get(2)?,
                active: r.get(3)?,
            })
        }))?;
        db(rows.collect())
    }
    pub fn set_actor_active(&mut self, actor: &str, active: bool) -> Result<()> {
        self.write()?;
        let role: String = self
            .conn
            .query_row(
                "SELECT role FROM actor WHERE firm_id=? AND id=?",
                params![self.firm_id, actor],
                |r| r.get(0),
            )
            .map_err(|_| "BUSINESS_ACCESS_DENIED")?;
        if role == "local_admin" {
            return Err("BUSINESS_LAST_ADMIN".into());
        }
        if !active {
            let assigned:bool=db(self.conn.query_row("SELECT EXISTS(SELECT 1 FROM mission_member mm JOIN mission m ON m.firm_id=mm.firm_id AND m.id=mm.mission_id WHERE mm.firm_id=? AND mm.actor_id=? AND m.state IN ('draft','active'))",params![self.firm_id,actor],|r|r.get(0)))?;
            if assigned {
                return Err("BUSINESS_ACTOR_ASSIGNED".into());
            }
        }
        let tx = db(self.conn.transaction())?;
        let n = db(tx.execute(
            "UPDATE actor SET active=? WHERE firm_id=? AND id=? AND active<>?",
            params![active, self.firm_id, actor, active],
        ))?;
        if n == 1 {
            Self::event(
                &tx,
                &self.firm_id,
                &self.actor_id,
                None,
                if active {
                    "actor_reactivated"
                } else {
                    "actor_deactivated"
                },
                actor,
            )?;
        }
        db(tx.commit())?;
        Ok(())
    }
    pub fn events(&self) -> Result<Vec<Event>> {
        self.write()?;
        let mut s=db(self.conn.prepare("SELECT seq,action,target_id,mission_id,actor_id,occurred_at FROM audit_event WHERE firm_id=? ORDER BY seq DESC LIMIT 200"))?;
        let rows = db(s.query_map([&self.firm_id], |r| {
            Ok(Event {
                seq: r.get(0)?,
                action: r.get(1)?,
                target_id: r.get(2)?,
                mission_id: r.get(3)?,
                actor_id: r.get(4)?,
                occurred_at: r.get(5)?,
            })
        }))?;
        db(rows.collect())
    }
}
#[cfg(test)]
mod tests;
