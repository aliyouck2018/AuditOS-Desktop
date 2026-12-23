use super::*;
use auditos_foundation::{CabinetInput, Mode};
fn profile() -> Profile {
    Profile {
        schema_version: 1,
        cabinet: CabinetInput {
            name: "Cabinet Fictif M2".into(),
            country: "CM".into(),
            currency: "XAF".into(),
            address: "".into(),
            registration: "DEMO".into(),
            actor: "Auditeur Démo".into(),
            mode: Mode::Local,
        },
        edition: Edition::Standard,
        role: "local_admin".into(),
    }
}
fn client() -> ClientInput {
    ClientInput {
        code: "CL-001".into(),
        name: "Société Azur Fictive".into(),
        identifier: "FICTIF-01".into(),
        jurisdiction: "CM".into(),
        sector: "Distribution".into(),
        notes: "Dossier initial fictif".into(),
    }
}
fn mission(client_id: String, actor: String) -> MissionInput {
    MissionInput {
        client_id,
        reference: "CAC-2026-01".into(),
        mission_type: "cac".into(),
        mandate: "M-01".into(),
        period_start: "2026-01-01".into(),
        period_end: "2026-12-31".into(),
        currency: "XAF".into(),
        pack: Pack::Syscohada,
        due_date: "2027-05-31".into(),
        lead_actor_id: actor,
        member_ids: vec![],
    }
}
fn setup() -> (tempfile::TempDir, Repository) {
    let dir = tempfile::tempdir().unwrap();
    let r = Repository::open(
        &dir.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    (dir, r)
}
#[test]
fn sqlcipher_reopen_and_wrong_key() {
    let (dir, mut r) = setup();
    let c = r.add_client(client()).unwrap();
    let m = r
        .create_mission(mission(c.clone(), r.actor_id.clone()))
        .unwrap();
    drop(r);
    let file = dir.path().join("business.db");
    let raw = std::fs::read(&file).unwrap();
    assert!(!raw.starts_with(b"SQLite format 3\0"));
    assert!(!raw
        .windows("Société Azur Fictive".len())
        .any(|b| b == "Société Azur Fictive".as_bytes()));
    assert!(Repository::open(&file, &derive_key(&[8; 32]), &profile()).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), raw);
    let r = Repository::open(&file, &derive_key(&[7; 32]), &profile()).unwrap();
    let s = r.snapshot().unwrap();
    assert_eq!(s.clients[0].id, c);
    assert_eq!(s.missions[0].id, m);
    assert!(!s.cipher_version.is_empty());
}
#[test]
fn unknown_and_plaintext_db_refused() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("plain.db");
    let c = Connection::open(&file).unwrap();
    c.execute_batch("CREATE TABLE data(x); INSERT INTO data VALUES('plain');")
        .unwrap();
    drop(c);
    let bytes = std::fs::read(&file).unwrap();
    assert!(Repository::open(&file, &derive_key(&[7; 32]), &profile()).is_err());
    assert_eq!(std::fs::read(file).unwrap(), bytes);
}
#[test]
fn clients_versioned_duplicates_atomic() {
    let (_dir, mut r) = setup();
    let c = r.add_client(client()).unwrap();
    assert_eq!(
        r.add_permanent_version(&c, "Mise à jour fictive").unwrap(),
        2
    );
    let mut i = client();
    i.code = "cl-001".into();
    assert!(r.add_client(i).is_err());
    let s = r.snapshot().unwrap();
    assert_eq!(s.clients.len(), 1);
    assert_eq!(s.clients[0].permanent_version, 2);
    assert_eq!(
        r.conn
            .query_row("SELECT count(*) FROM permanent_file", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert_eq!(r.events().unwrap().len(), 3);
}
#[test]
fn mission_validation_pack_duplicate_and_dates() {
    let (_dir, mut r) = setup();
    let c = r.add_client(client()).unwrap();
    let input = mission(c, r.actor_id.clone());
    let mut i = input.clone();
    i.pack = Pack::Banking;
    assert_eq!(r.create_mission(i).unwrap_err(), "PACK_NOT_ENTITLED");
    let mut i = input.clone();
    i.pack = Pack::Insurance;
    assert_eq!(r.create_mission(i).unwrap_err(), "PACK_NOT_ENTITLED");
    let mut i = input.clone();
    i.period_end = "2026-02-29".into();
    assert_eq!(r.create_mission(i).unwrap_err(), "BUSINESS_INVALID_DATE");
    let mut i = input.clone();
    i.currency = "XOF".into();
    assert_eq!(
        r.create_mission(i).unwrap_err(),
        "BUSINESS_CURRENCY_INVALID"
    );
    r.create_mission(input.clone()).unwrap();
    let mut i = input;
    i.reference = "CAC-2026-02".into();
    assert!(r.create_mission(i).is_err());
    assert_eq!(r.snapshot().unwrap().missions.len(), 1);
}
#[test]
fn acceptance_gate_and_planning() {
    let (_dir, mut r) = setup();
    let c = r.add_client(client()).unwrap();
    let local = r.actor_id.clone();
    let m = r.create_mission(mission(c, local.clone())).unwrap();
    let task = TaskInput {
        title: "Inventaire fictif".into(),
        due_date: "2027-03-15".into(),
        assignee_id: local,
        estimated_minutes: 120,
    };
    assert_eq!(
        r.add_task(&m, task.clone()).unwrap_err(),
        "BUSINESS_MISSION_NOT_ACTIVE"
    );
    let mut dec = DecisionInput {
        independence: "issue".into(),
        conflict: "clear".into(),
        decision: "accept".into(),
        rationale: "Contrôle fictif documenté".into(),
    };
    assert_eq!(
        r.decide(&m, dec.clone()).unwrap_err(),
        "BUSINESS_ACCEPTANCE_BLOCKED"
    );
    assert!(r.decision(&m).unwrap().is_none());
    dec.independence = "clear".into();
    r.decide(&m, dec.clone()).unwrap();
    assert!(r.decide(&m, dec).is_err());
    let t = r.add_task(&m, task).unwrap();
    r.complete_task(&m, &t).unwrap();
    assert_eq!(r.tasks(&m).unwrap()[0].status, "done");
    assert!(r.complete_task(&m, &t).is_err());
    assert!(r.conn.execute("DELETE FROM audit_event", []).is_err());
}
#[test]
fn foreign_scope_read_only_and_unknown_member_denied() {
    let (_dir, mut r) = setup();
    let c = r.add_client(client()).unwrap();
    let local = r.actor_id.clone();
    let m = r.create_mission(mission(c, local.clone())).unwrap();
    let outsider = r.add_actor("Collaborateur fictif", "read_only").unwrap();
    r.actor_id = outsider;
    assert!(r.tasks(&m).is_err());
    assert!(r.add_client(client()).is_err());
    assert!(r.snapshot().is_err());
    r.actor_id = local;
    assert!(r.tasks("not-a-mission").is_err());
    let prev = r.firm_id.clone();
    r.firm_id = id();
    assert!(r.tasks(&m).is_err());
    r.firm_id = prev;
    assert!(r.add_actor("Impossible", "local_admin").is_err());
}
#[test]
fn wrong_profile_refused_and_key_separation() {
    let (dir, r) = setup();
    drop(r);
    let mut p = profile();
    p.cabinet.name = "Autre cabinet".into();
    assert!(Repository::open(&dir.path().join("business.db"), &derive_key(&[7; 32]), &p).is_err());
    assert_ne!(*derive_key(&[7; 32]), [7; 32]);
    assert_eq!(*derive_key(&[7; 32]), *derive_key(&[7; 32]));
}
