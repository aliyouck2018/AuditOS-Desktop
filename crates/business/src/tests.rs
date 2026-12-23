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
        business_binding: None,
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

#[test]
fn document_versions_are_encrypted_scoped_and_immutable() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let (dir, mut r) = setup();
    let c = r.add_client(client()).unwrap();
    let mut other = client();
    other.code = "OTHER".into();
    let d = r.add_client(other).unwrap();
    let first = b"%PDF-1.7\nfixture-original-unique-12345";
    let doc_input = DocumentInput {
        file_name: "statuts.pdf".into(),
        content_base64: STANDARD.encode(first),
        series_id: None,
    };
    let first_id = r.add_document(&c, doc_input.clone()).unwrap();
    let meta = r.documents(&c).unwrap();
    let series = meta[0].series_id.clone();
    let second = DocumentInput {
        file_name: "statuts-v2.pdf".into(),
        content_base64: STANDARD.encode(b"%PDF-1.7\nfixture-revised"),
        series_id: Some(series.clone()),
    };
    assert!(r.add_document(&d, second.clone()).is_err());
    let second_id = r.add_document(&c, second.clone()).unwrap();
    assert_ne!(first_id, second_id);
    assert!(r.add_document(&c, second).is_err());
    assert_eq!(r.documents(&c).unwrap().len(), 2);
    assert!(r.document_content(&d, &first_id).is_err());
    assert_eq!(
        STANDARD
            .decode(r.document_content(&c, &first_id).unwrap().content_base64)
            .unwrap(),
        first
    );
    let mut invalid = doc_input.clone();
    invalid.file_name = "../x.pdf".into();
    assert!(r.add_document(&c, invalid).is_err());
    let mut invalid = doc_input;
    invalid.file_name = "wrong.png".into();
    assert!(r.add_document(&c, invalid).is_err());
    let invalid = DocumentInput {
        file_name: "too-large.pdf".into(),
        content_base64: "A".repeat(7_000_000),
        series_id: None,
    };
    assert!(r.add_document(&c, invalid).is_err());
    assert!(r
        .conn
        .execute("DELETE FROM permanent_document", [])
        .is_err());
    drop(r);
    let bytes = std::fs::read(dir.path().join("business.db")).unwrap();
    assert!(!bytes.windows(first.len()).any(|w| w == first));
    let mut r = Repository::open(
        &dir.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    assert_eq!(
        STANDARD
            .decode(r.document_content(&c, &first_id).unwrap().content_base64)
            .unwrap(),
        first
    );
}
#[test]
fn permanent_history_reuse_and_actor_lifecycle() {
    let (_d, mut r) = setup();
    let c = r.add_client(client()).unwrap();
    let local = r.actor_id.clone();
    r.add_permanent_version(&c, "Nouveau").unwrap();
    assert_eq!(r.reuse_permanent_version(&c, 1).unwrap(), 3);
    let h = r.permanent_history(&c).unwrap();
    assert_eq!(h.len(), 3);
    assert_eq!(h[0].notes, h[2].notes);
    assert!(r
        .conn
        .execute("UPDATE permanent_file SET notes='x'", [])
        .is_err());
    assert_eq!(
        r.set_actor_active(&local, false).unwrap_err(),
        "BUSINESS_LAST_ADMIN"
    );
    let a = r.add_actor("Fictif", "manager").unwrap();
    r.set_actor_active(&a, false).unwrap();
    assert!(
        !r.snapshot()
            .unwrap()
            .actors
            .iter()
            .find(|v| v.id == a)
            .unwrap()
            .active
    );
    let mut m = mission(c, a.clone());
    assert!(r.create_mission(m.clone()).is_err());
    r.set_actor_active(&a, true).unwrap();
    m.member_ids = vec![a.clone()];
    let mid = r.create_mission(m).unwrap();
    assert!(r.members(&mid).unwrap().iter().any(|v| v.id == a));
    assert_eq!(
        r.set_actor_active(&a, false).unwrap_err(),
        "BUSINESS_ACTOR_ASSIGNED"
    );
}
#[test]
fn migration_from_real_v1_preserves_rows() {
    let (d, r) = setup();
    let file = d.path().join("business.db");
    // Remove only v2 objects within a temporary fixture to recreate a v1 schema.
    r.conn.execute_batch("DROP TRIGGER permanent_document_no_update; DROP TRIGGER permanent_document_no_delete; DROP TABLE permanent_document; DROP TRIGGER permanent_note_no_update; DROP TRIGGER permanent_note_no_delete; PRAGMA user_version=1;").unwrap();
    drop(r);
    // Write encrypted legacy rows directly, as the prior version did.
    let conn = Connection::open(&file).unwrap();
    conn.execute_batch(&format!(
        "PRAGMA key=\"x'{}'\"; PRAGMA foreign_keys=ON;",
        hex::encode(derive_key(&[7; 32]).as_ref())
    ))
    .unwrap();
    let (firm, actor): (String, String) = conn
        .query_row(
            "SELECT f.id,a.id FROM firm f JOIN actor a ON f.id=a.firm_id",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    conn.execute("INSERT INTO client(id,firm_id,client_code,legal_name,identifier,jurisdiction,sector,created_by) VALUES('legacy',?,'V1','Client legacy','','CM','Services',?)",params![firm,actor]).unwrap();
    conn.execute("INSERT INTO permanent_file(id,firm_id,client_id,version,notes,created_by) VALUES('legacy-notes',?,'legacy',1,'Notes V1',?)",params![firm,actor]).unwrap();
    drop(conn);
    let mut r = Repository::open(&file, &derive_key(&[7; 32]), &profile()).unwrap();
    assert_eq!(r.snapshot().unwrap().clients[0].notes, "Notes V1");
    assert_eq!(
        r.conn
            .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert_eq!(r.add_permanent_version("legacy", "Notes V2").unwrap(), 2);
}
#[test]
fn native_service_contract_requires_profile_and_rejects_untrusted_fields() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("foundation-profile-v1.enc");
    let master = [9; 32];
    let lease = auditos_foundation::ProfileLease::acquire(&p).unwrap();
    let mut service = LocalService::new(
        lease,
        auditos_foundation::Store::new(p.clone(), master, Edition::Standard),
        &master,
    )
    .unwrap();
    assert_eq!(
        service.execute(Request::Snapshot {}).unwrap_err(),
        "PROFILE_REQUIRED"
    );
    assert!(
        serde_json::from_str::<Request>(r#"{"action":"snapshot","key":"BAD","path":"x"}"#).is_err()
    );
    service.initialize_profile(profile().cabinet).unwrap();
    let first = service.execute(Request::Snapshot {}).unwrap();
    assert!(first["clients"].as_array().unwrap().is_empty());
    let req: Request =
        serde_json::from_value(serde_json::json!({"action":"add_client","input":client()}))
            .unwrap();
    let id = service.execute(req).unwrap();
    let req: Request =
        serde_json::from_value(serde_json::json!({"action":"permanent_history","clientId":id}))
            .unwrap();
    assert_eq!(service.execute(req).unwrap().as_array().unwrap().len(), 1);
    drop(service);
    let lease = auditos_foundation::ProfileLease::acquire(&p).unwrap();
    let mut service = LocalService::new(
        lease,
        auditos_foundation::Store::new(p.clone(), master, Edition::Standard),
        &master,
    )
    .unwrap();
    assert_eq!(
        service.execute(Request::Snapshot {}).unwrap()["clients"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    drop(service);
    std::fs::remove_file(&p).unwrap();
    let lease = auditos_foundation::ProfileLease::acquire(&p).unwrap();
    assert!(LocalService::new(
        lease,
        auditos_foundation::Store::new(p, master, Edition::Standard),
        &master
    )
    .is_err());
}

fn local_service(p: &Path, master: [u8; 32]) -> Result<LocalService> {
    let lease = auditos_foundation::ProfileLease::acquire(p).unwrap();
    LocalService::new(
        lease,
        auditos_foundation::Store::new(p.to_path_buf(), master, Edition::Standard),
        &master,
    )
}
#[test]
fn initialized_database_loss_never_recreates_and_restoration_reopens() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("foundation-profile-v1.enc");
    let database = d.path().join("business-v1.db");
    let saved = d.path().join("saved.db");
    let master = [12; 32];
    let mut s = local_service(&p, master).unwrap();
    s.initialize_profile(profile().cabinet).unwrap();
    s.execute(Request::AddClient { input: client() }).unwrap();
    drop(s);
    let raw = std::fs::read(&p).unwrap();
    std::fs::rename(&database, &saved).unwrap();
    assert_eq!(
        local_service(&p, master).err().unwrap(),
        "BUSINESS_DATABASE_MISSING"
    );
    assert!(!database.exists());
    assert_eq!(std::fs::read(&p).unwrap(), raw);
    std::fs::rename(&saved, &database).unwrap();
    let mut s = local_service(&p, master).unwrap();
    assert_eq!(
        s.execute(Request::Snapshot {}).unwrap()["clients"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
#[test]
fn pending_initialization_restarts_before_create_or_after_commit() {
    use auditos_foundation::{BusinessBinding, BusinessState, Store};
    for committed in [false, true] {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("foundation-profile-v1.enc");
        let database = d.path().join("business-v1.db");
        let master = [13; 32];
        let store = Store::new(p.clone(), master, Edition::Standard);
        let profile = store.initialize(profile().cabinet).unwrap(); // existing M1 profile
        let identity = id();
        store
            .bind_business(BusinessBinding {
                id: identity.clone(),
                state: BusinessState::Pending,
            })
            .unwrap();
        if committed {
            let r =
                Repository::create(&database, &derive_key(&master), &profile, &identity).unwrap();
            drop(r)
        }
        let mut s = local_service(&p, master).unwrap();
        assert!(s.execute(Request::Snapshot {}).unwrap()["clients"]
            .as_array()
            .unwrap()
            .is_empty());
        let b = store.load().unwrap().unwrap().business_binding.unwrap();
        assert_eq!(b.id, identity);
        assert_eq!(b.state, BusinessState::Ready);
        assert!(store
            .bind_business(BusinessBinding {
                id: id(),
                state: BusinessState::Ready
            })
            .is_err());
    }
}
#[test]
fn incomplete_initialization_and_replacement_database_refused() {
    use auditos_foundation::{BusinessBinding, BusinessState, Store};
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("foundation-profile-v1.enc");
    let database = d.path().join("business-v1.db");
    let master = [14; 32];
    let store = Store::new(p.clone(), master, Edition::Standard);
    let profile = store.initialize(profile().cabinet).unwrap();
    let identity = id();
    store
        .bind_business(BusinessBinding {
            id: identity.clone(),
            state: BusinessState::Pending,
        })
        .unwrap();
    std::fs::write(&database, []).unwrap();
    let mut s = local_service(&p, master).unwrap();
    assert_eq!(
        s.execute(Request::Snapshot {}).unwrap_err(),
        "BUSINESS_INITIALIZATION_INTERRUPTED"
    );
    assert_eq!(std::fs::metadata(&database).unwrap().len(), 0);
    drop(s);
    std::fs::remove_file(&database).unwrap(); // simulated operator intervention, not implementation
    let foreign = Repository::create(&database, &derive_key(&master), &profile, &id()).unwrap();
    drop(foreign);
    let raw = std::fs::read(&database).unwrap();
    let mut s = local_service(&p, master).unwrap();
    assert_eq!(
        s.execute(Request::Snapshot {}).unwrap_err(),
        "BUSINESS_BINDING_MISMATCH"
    );
    assert_eq!(std::fs::read(&database).unwrap(), raw);
}
#[test]
fn existing_development_m2_database_adopted_with_existing_identity() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("foundation-profile-v1.enc");
    let database = d.path().join("business-v1.db");
    let master = [15; 32];
    let store = auditos_foundation::Store::new(p.clone(), master, Edition::Standard);
    let profile = store.initialize(profile().cabinet).unwrap();
    let identity = id();
    let mut r = Repository::create(&database, &derive_key(&master), &profile, &identity).unwrap();
    r.add_client(client()).unwrap();
    drop(r);
    let mut s = local_service(&p, master).unwrap();
    assert_eq!(
        s.execute(Request::Snapshot {}).unwrap()["clients"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        store.load().unwrap().unwrap().business_binding.unwrap().id,
        identity
    );
}
