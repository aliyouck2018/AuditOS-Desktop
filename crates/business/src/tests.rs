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
    r.conn.execute_batch("DROP TABLE mission_letter; DROP TABLE m4_compare_row; DROP TABLE m4_compare; DROP TABLE m4_record; DROP TABLE m4_binding; DROP TABLE m4_catalogue; DROP TABLE materiality_version; DROP TABLE entity_assessment; DROP TABLE import_source_chunk; DROP TABLE import_stage_chunk; DROP TABLE import_stage; ALTER TABLE import_dataset DROP COLUMN source_chunked; DROP TABLE analysis_note; DROP TABLE bank_allocation; DROP TABLE bank_match; DROP TABLE data_run; DROP TABLE import_entry; DROP TABLE import_dataset; DROP TABLE import_profile; DROP TRIGGER permanent_document_no_update; DROP TRIGGER permanent_document_no_delete; DROP TABLE permanent_document; DROP TRIGGER permanent_note_no_update; DROP TRIGGER permanent_note_no_delete; PRAGMA user_version=1;").unwrap();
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
        9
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

fn import_format() -> ImportFormat {
    ImportFormat {
        header_row: 3,
        delimiter: ";".into(),
        encoding: "utf-8".into(),
        sheet: None,
    }
}
fn import_spec() -> ImportSpec {
    ImportSpec {
        format: import_format(),
        account: 0,
        date: 1,
        label: Some(2),
        journal: None,
        sequence_ref: None,
        mode: "dc".into(),
        debit: Some(3),
        credit: Some(4),
        amount: None,
        direction: None,
        decimal_separator: ",".into(),
        group_separator: "".into(),
        date_format: "dmy".into(),
        scale: 0,
    }
}
fn import_source(name: &str, bytes: &[u8]) -> ImportSource {
    use base64::{engine::general_purpose::STANDARD, Engine};
    ImportSource {
        file_name: name.into(),
        content_base64: STANDARD.encode(bytes),
    }
}
const CSV_GL:&[u8]=b"\xef\xbb\xbfCabinet fictif\nExercice 2026\nCompte;Date;Libelle;Debit;Credit\n001;01/01/2026;VENTE-FICTIVE-M34;9007199254740993;\n701;01/01/2026;VENTE-FICTIVE-M34;;9007199254740993\n";
fn active_import_mission(r: &mut Repository) -> String {
    let c = r.add_client(client()).unwrap();
    let m = r.create_mission(mission(c, r.actor_id.clone())).unwrap();
    r.decide(
        &m,
        DecisionInput {
            independence: "clear".into(),
            conflict: "clear".into(),
            decision: "accept".into(),
            rationale: "Tests fictifs".into(),
        },
    )
    .unwrap();
    m
}
#[test]
fn import_exact_atomic_encrypted_and_paged() {
    let (d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let src = || import_source("gl.csv", CSV_GL);
    let inspect = r.inspect_import(&m, src(), import_format()).unwrap();
    assert_eq!(inspect["headers"][0], "Compte");
    assert_eq!(inspect["headerCandidates"][2]["row"], 3);
    let report = r.analyze_import(&m, src(), import_spec()).unwrap();
    assert_eq!(report["debitMinor"], "9007199254740993");
    assert_eq!(report["status"], "validated_unreconciled");
    assert_eq!(
        r.commit_import(&m, src(), import_spec(), "bad", "Balance absente")
            .unwrap_err(),
        "IMPORT_SOURCE_CHANGED"
    );
    let sha = report["sha256"].as_str().unwrap();
    let p = r
        .save_import_profile(&m, "Fictif", src(), import_spec())
        .unwrap();
    assert_eq!(r.import_profiles(&m).unwrap()[0]["id"], p);
    let ds = r
        .commit_import(&m, src(), import_spec(), sha, "Balance absente")
        .unwrap();
    assert!(r
        .commit_import(&m, src(), import_spec(), sha, "Balance absente")
        .is_err());
    assert_eq!(r.import_datasets(&m).unwrap().as_array().unwrap().len(), 1);
    let page = r.import_page(&m, &ds, "001", 0, 50).unwrap();
    assert_eq!(page["total"], 1);
    assert_eq!(page["rows"][0]["account"], "001");
    assert_eq!(
        r.import_page(&m, &ds, "", 1, 1).unwrap()["rows"][0]["sourceRow"],
        5
    );
    assert!(r.import_page("other", &ds, "", 0, 50).is_err());
    assert!(r
        .conn
        .execute("UPDATE import_entry SET account='fake'", [])
        .is_err());
    assert!(r.conn.execute("DELETE FROM import_dataset", []).is_err());
    assert_eq!(
        r.import_original(&m, &ds).unwrap()["contentBase64"],
        src().content_base64
    );
    drop(r);
    let raw = std::fs::read(d.path().join("business.db")).unwrap();
    assert!(!raw
        .windows(b"VENTE-FICTIVE-M34".len())
        .any(|w| w == b"VENTE-FICTIVE-M34"));
    let r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    assert_eq!(r.import_page(&m, &ds, "", 0, 50).unwrap()["total"], 2);
}
#[test]
fn import_rejects_invalid_and_draft() {
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let bad=b"Cabinet\nExercice\nCompte;Date;Libelle;Debit;Credit\n001;31/02/2026;Erreur;1;\n701;01/01/2026;Erreur;1;1\n";
    let src = || import_source("invalid.csv", bad);
    let a = r.analyze_import(&m, src(), import_spec()).unwrap();
    assert_eq!(a["invalidRecords"], 2);
    assert_eq!(a["status"], "blocked");
    assert!(r
        .commit_import(
            &m,
            src(),
            import_spec(),
            a["sha256"].as_str().unwrap(),
            "test"
        )
        .is_err());
    assert!(r
        .import_datasets(&m)
        .unwrap()
        .as_array()
        .unwrap()
        .is_empty());
    let malformed = b"A\nB\nCompte;Date;Libelle;Debit;Credit\n001;01/01/2026;\"non termine;1;";
    assert!(r
        .analyze_import(&m, import_source("bad.csv", malformed), import_spec())
        .is_err());
    let mut c = client();
    c.code = "SECOND".into();
    let c = r.add_client(c).unwrap();
    let mut mi = mission(c, r.actor_id.clone());
    mi.reference = "DRAFT".into();
    let draft = r.create_mission(mi).unwrap();
    assert_eq!(
        r.inspect_import(&draft, src(), import_format())
            .unwrap_err(),
        "BUSINESS_MISSION_NOT_ACTIVE"
    );
}
#[test]
fn import_signed_and_direction_exact() {
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut s = import_spec();
    s.mode = "signed".into();
    s.debit = None;
    s.credit = None;
    s.amount = Some(3);
    let data=b"Cabinet\nExercice\nCompte;Date;Libelle;Montant\n001;01/01/2026;A;1 000\n701;01/01/2026;B;-1 000\n";
    s.group_separator = " ".into();
    assert_eq!(
        r.analyze_import(&m, import_source("signed.csv", data), s.clone())
            .unwrap()["debitMinor"],
        "1000"
    );
    s.mode = "direction".into();
    s.direction = Some(4);
    let data=b"Cabinet\nExercice\nCompte;Date;Libelle;Montant;Sens\n001;01/01/2026;A;1 000;D\n701;01/01/2026;B;1 000;C\n";
    assert_eq!(
        r.analyze_import(&m, import_source("direction.csv", data), s)
            .unwrap()["status"],
        "validated_unreconciled"
    );
}
#[test]
fn import_xlsx_sheet_and_raw_exact_values() {
    use std::io::{Cursor, Write};
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    let wb = r#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Notes" r:id="r1"/><sheet name="GL" r:id="r2"/></sheets></workbook>"#;
    let rel = r#"<Relationships><Relationship Id="r1" Type="x/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="r2" Type="x/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#;
    let sheet = r#"<worksheet><sheetData><row r="3"><c r="A3" t="inlineStr"><is><t>Compte</t></is></c><c r="B3" t="inlineStr"><is><t>Date</t></is></c><c r="C3" t="inlineStr"><is><t>Libelle</t></is></c><c r="D3" t="inlineStr"><is><t>Debit</t></is></c><c r="E3" t="inlineStr"><is><t>Credit</t></is></c></row><row r="4"><c r="A4" t="inlineStr"><is><t>001</t></is></c><c r="B4"><v>46023</v></c><c r="D4"><v>9007199254740993</v></c></row><row r="5"><c r="A5" t="inlineStr"><is><t>701</t></is></c><c r="B5"><v>46023</v></c><c r="E5"><v>9007199254740993</v></c></row></sheetData></worksheet>"#;
    for (name, body) in [
        ("xl/workbook.xml", wb),
        ("xl/_rels/workbook.xml.rels", rel),
        ("xl/worksheets/sheet1.xml", "<worksheet/>"),
        ("xl/worksheets/sheet2.xml", sheet),
    ] {
        z.start_file(name, options).unwrap();
        z.write_all(body.as_bytes()).unwrap();
    }
    let bytes = z.finish().unwrap().into_inner();
    let mut s = import_spec();
    s.format.sheet = Some("GL".into());
    s.date_format = "excel".into();
    let a = r
        .analyze_import(&m, import_source("test.xlsx", &bytes), s)
        .unwrap();
    assert_eq!(a["status"], "validated_unreconciled");
    assert_eq!(a["debitMinor"], "9007199254740993");
    assert_eq!(a["preview"][0]["account"], "001");
    assert_eq!(a["preview"][0]["date"], "2026-01-01");
}
#[test]
fn migration_v2_to_v3_preserves_client_and_documents() {
    let (d, mut r) = setup();
    let c = r.add_client(client()).unwrap();
    r.conn.execute_batch("DROP TABLE mission_letter; DROP TABLE m4_compare_row; DROP TABLE m4_compare; DROP TABLE m4_record; DROP TABLE m4_binding; DROP TABLE m4_catalogue; DROP TABLE materiality_version; DROP TABLE entity_assessment; DROP TABLE import_source_chunk; DROP TABLE import_stage_chunk; DROP TABLE import_stage; ALTER TABLE import_dataset DROP COLUMN source_chunked; DROP TABLE analysis_note; DROP TABLE bank_allocation; DROP TABLE bank_match; DROP TABLE data_run; DROP TABLE import_entry; DROP TABLE import_dataset; DROP TABLE import_profile; PRAGMA user_version=2;").unwrap();
    drop(r);
    let r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    assert_eq!(r.snapshot().unwrap().clients[0].id, c);
    assert_eq!(
        r.conn
            .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        9
    );
    assert_eq!(
        r.conn
            .query_row("SELECT count(*) FROM import_dataset", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
}
fn analysis_fixture(r: &mut Repository) -> (String, String) {
    let m = active_import_mission(r);
    let mut s = import_spec();
    s.format.header_row = 1;
    s.journal = Some(5);
    s.sequence_ref = Some(6);
    let data=b"Compte;Date;Libelle;Debit;Credit;Journal;Piece\n521;01/01/2026;A;100;;BQ;1\n521;02/01/2026;B;60;;BQ;3\n521;02/01/2026;B;60;;BQ;3\n701;02/01/2026;V;;220;VE;1\n";
    let src = || import_source("gl.csv", data);
    let report = r.analyze_import(&m, src(), s.clone()).unwrap();
    let ds = r
        .commit_import(
            &m,
            src(),
            s,
            report["sha256"].as_str().unwrap(),
            "Balance à comparer",
        )
        .unwrap();
    (m, ds)
}
fn ref_spec(kind: &str) -> ReferenceSpec {
    ReferenceSpec {
        format: ImportFormat {
            header_row: 1,
            ..import_format()
        },
        kind: kind.into(),
        account: Some(0),
        date: Some(0),
        debit: Some(1),
        credit: Some(2),
        amount: Some(1),
        opening: None,
        closing: None,
        label: None,
        decimal_separator: ",".into(),
        group_separator: "".into(),
        date_format: "dmy".into(),
        currency: "XAF".into(),
        period_start: "2026-01-01".into(),
        period_end: "2026-12-31".into(),
        comparable_scope: "Même exercice et périmètre".into(),
        bank_account: "521".into(),
        bank_sign: "positive_inflow".into(),
        days: 3,
    }
}
#[test]
fn balance_reference_and_replay() {
    let (d, mut r) = setup();
    let (m, ds) = analysis_fixture(&mut r);
    let bytes = b"Compte;Debit;Credit;Ouverture;Cloture\n521;220;0;10;230\n701;0;220;0;-220\n";
    let mut s = ref_spec("balance");
    s.opening = Some(3);
    s.closing = Some(4);
    let out = r
        .reconcile(&m, &ds, import_source("balance.csv", bytes), s.clone())
        .unwrap();
    assert_eq!(out["result"]["differences"], 0);
    let run = out["id"].as_str().unwrap();
    assert_eq!(r.replay_run(&m, &ds, run).unwrap()["matches"], true);
    assert_eq!(
        r.data_run_original(&m, &ds, run).unwrap()["contentBase64"],
        import_source("balance.csv", bytes).content_base64
    );
    assert!(r
        .conn
        .execute("UPDATE data_run SET result_json='{}'", [])
        .is_err());
    let out = r
        .reconcile(
            &m,
            &ds,
            import_source(
                "balance2.csv",
                b"Compte;Debit;Credit;Ouverture;Cloture\n521;221;0;10;230\n",
            ),
            s.clone(),
        )
        .unwrap();
    assert_eq!(out["result"]["differences"], 2);
    s.currency = "EUR".into();
    assert!(r
        .reconcile(&m, &ds, import_source("balance.csv", bytes), s)
        .is_err());
    drop(r);
    let r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    assert_eq!(r.replay_run(&m, &ds, run).unwrap()["matches"], true);
}
#[test]
fn bank_multiple_groups_and_atomic_reuse() {
    let (_d, mut r) = setup();
    let (m, ds) = analysis_fixture(&mut r);
    let out = r
        .reconcile(
            &m,
            &ds,
            import_source(
                "bank.csv",
                b"Date;Montant\n01/01/2026;40\n01/01/2026;60\n02/01/2026;120\n",
            ),
            ref_spec("bank"),
        )
        .unwrap();
    let run = out["id"].as_str().unwrap();
    assert_eq!(out["result"]["candidateCount"], 2);
    assert!(r
        .confirm_bank(&m, &ds, run, vec![2], vec![2], "wrong total")
        .is_err());
    r.confirm_bank(&m, &ds, run, vec![2], vec![2, 3], "split")
        .unwrap();
    r.confirm_bank(&m, &ds, run, vec![3, 4], vec![4], "group")
        .unwrap();
    assert!(r
        .confirm_bank(&m, &ds, run, vec![2], vec![2, 3], "duplicate allocation")
        .is_err());
    assert_eq!(
        r.data_run_detail(&m, &ds, run).unwrap()["matches"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(r.replay_run(&m, &ds, run).unwrap()["matches"], true);
}
#[test]
fn analytics_exact_and_annotation() {
    let (_d, mut r) = setup();
    let (m, ds) = analysis_fixture(&mut r);
    let out = r
        .analytics(
            &m,
            &ds,
            AnalyticsSpec {
                cutoff_days: 3,
                near_days: 3,
                account: "".into(),
            },
        )
        .unwrap();
    let x = &out["result"];
    assert_eq!(x["records"], 4);
    assert_eq!(x["duplicateGroupCount"], 1);
    assert_eq!(x["sequenceGapCount"], 1);
    assert_eq!(x["cutoffCount"], 4);
    assert_eq!(x["benfordEligible"], 4);
    let run = out["id"].as_str().unwrap();
    r.annotate_run(&m, &ds, run, "Lignes 3 et 4", "investigate", "Test")
        .unwrap();
    assert_eq!(
        r.data_run_detail(&m, &ds, run).unwrap()["notes"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(r.replay_run(&m, &ds, run).unwrap()["matches"], true);
    assert!(r.data_run_detail("other", &ds, run).is_err());
}
#[test]
fn migration_v3_to_v4_preserves_entries() {
    let (d, mut r) = setup();
    let (m, ds) = analysis_fixture(&mut r);
    r.conn.execute_batch("DROP TABLE mission_letter; DROP TABLE m4_compare_row; DROP TABLE m4_compare; DROP TABLE m4_record; DROP TABLE m4_binding; DROP TABLE m4_catalogue; DROP TABLE materiality_version; DROP TABLE entity_assessment; DROP TABLE import_source_chunk; DROP TABLE import_stage_chunk; DROP TABLE import_stage; ALTER TABLE import_dataset DROP COLUMN source_chunked; DROP TABLE analysis_note; DROP TABLE bank_allocation; DROP TABLE bank_match; DROP TABLE data_run; ALTER TABLE import_entry DROP COLUMN source_record; ALTER TABLE import_entry DROP COLUMN journal; ALTER TABLE import_entry DROP COLUMN sequence_ref; PRAGMA user_version=3;").unwrap();
    drop(r);
    let mut r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    assert_eq!(r.import_page(&m, &ds, "", 0, 50).unwrap()["total"], 4);
    let out = r
        .analytics(
            &m,
            &ds,
            AnalyticsSpec {
                cutoff_days: 3,
                near_days: 3,
                account: "".into(),
            },
        )
        .unwrap();
    assert_eq!(out["result"]["sequenceMissingMetadata"], 4);
}
#[test]
#[ignore]
fn native_import_benchmark_100k() {
    use std::time::Instant;
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut s = import_spec();
    s.format.header_row = 1;
    let mut csv = String::from("Compte;Date;Libelle;Debit;Credit\n");
    for _ in 0..50_000 {
        csv.push_str("521;01/01/2026;A;100;\n701;01/01/2026;B;;100\n")
    }
    let src = || import_source("benchmark.csv", csv.as_bytes());
    let time = Instant::now();
    let report = r.analyze_import(&m, src(), s.clone()).unwrap();
    let parse = time.elapsed();
    let time = Instant::now();
    let ds = r
        .commit_import(
            &m,
            src(),
            s,
            report["sha256"].as_str().unwrap(),
            "Synthetic benchmark",
        )
        .unwrap();
    let commit = time.elapsed();
    let time = Instant::now();
    let out = r
        .analytics(
            &m,
            &ds,
            AnalyticsSpec {
                cutoff_days: 3,
                near_days: 3,
                account: "".into(),
            },
        )
        .unwrap();
    let analytics = time.elapsed();
    assert_eq!(out["result"]["records"], 100_000);
    assert_eq!(out["result"]["debitMinor"], "5000000");
    println!(
        "100000 rows: analyze {:?}, commit {:?}, analytics {:?}",
        parse, commit, analytics
    );
}

#[test]
fn m38_same_source_and_empty_population_refused() {
    let (_d, mut r) = setup();
    let (m, ds) = analysis_fixture(&mut r);
    let original = r.import_original(&m, &ds).unwrap();
    let renamed = ImportSource {
        file_name: "balance.csv".into(),
        content_base64: original["contentBase64"].as_str().unwrap().into(),
    };
    let mut s = ref_spec("balance");
    s.debit = Some(3);
    s.credit = Some(4);
    assert_eq!(
        r.reconcile(&m, &ds, renamed, s).unwrap_err(),
        "RECON_CIRCULAR_SOURCE"
    );
    assert_eq!(
        r.analytics(
            &m,
            &ds,
            AnalyticsSpec {
                account: "INEXISTANT".into(),
                cutoff_days: 7,
                near_days: 3
            }
        )
        .unwrap_err(),
        "ANALYSIS_EMPTY_POPULATION"
    );
    assert!(r.data_runs(&m, &ds).unwrap().as_array().unwrap().is_empty());
}
#[test]
fn m38_missing_balance_is_not_zero() {
    let (_d, mut r) = setup();
    let (m, ds) = analysis_fixture(&mut r);
    let mut s = ref_spec("balance");
    s.opening = Some(3);
    s.closing = Some(4);
    let x = r
        .reconcile(
            &m,
            &ds,
            import_source(
                "balance.csv",
                b"Compte;Debit;Credit;O;C\n521;220;0;;\n701;0;220;0;-220\n",
            ),
            s,
        )
        .unwrap();
    assert_eq!(x["result"]["differences"], 1);
    assert_eq!(x["result"]["openingClosingChecked"], false);
    assert_eq!(x["result"]["rows"][0]["opening"], serde_json::Value::Null);
    assert_eq!(x["result"]["rows"][0]["status"], "missing_open_close");
}
#[test]
fn m38_unicode_directions() {
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut s = import_spec();
    s.format.header_row = 1;
    s.mode = "direction".into();
    s.debit = None;
    s.credit = None;
    s.amount = Some(3);
    s.direction = Some(4);
    let raw="Compte;Date;Libelle;Montant;Sens\n521;01/01/2026;A;10;débit\n701;01/01/2026;B;10;cre\u{301}dit\n";
    let out = r
        .analyze_import(&m, import_source("gl.csv", raw.as_bytes()), s)
        .unwrap();
    assert_eq!(out["status"], "validated_unreconciled");
}
#[test]
fn m38_xlsx_shared_expansion_refused() {
    use std::io::{Cursor, Write};
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let wb = r#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="GL" r:id="r1"/></sheets></workbook>"#;
    let rel = r#"<Relationships><Relationship Id="r1" Type="x/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#;
    let shared = format!("<sst><si><t>{}</t></si></sst>", "x".repeat(120_000));
    let mut sheet = String::from("<worksheet><sheetData>");
    for i in 1..=2000 {
        sheet.push_str(&format!(
            "<row r=\"{i}\"><c r=\"A{i}\" t=\"s\"><v>0</v></c></row>"
        ))
    }
    sheet.push_str("</sheetData></worksheet>");
    for (name, body) in [
        ("xl/workbook.xml", wb),
        ("xl/_rels/workbook.xml.rels", rel),
        ("xl/sharedStrings.xml", &shared),
        ("xl/worksheets/sheet1.xml", &sheet),
    ] {
        z.start_file(name, options).unwrap();
        z.write_all(body.as_bytes()).unwrap();
    }
    let bytes = z.finish().unwrap().into_inner();
    assert_eq!(
        r.inspect_import(&m, import_source("expansion.xlsx", &bytes), import_format())
            .unwrap_err(),
        "IMPORT_XLSX_LIMIT"
    );
}
#[test]
fn m38_cancel_job_rolls_back_and_barrier() {
    use std::sync::Arc;
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut s = import_spec();
    s.format.header_row = 1;
    let data = b"Compte;Date;Libelle;Debit;Credit\n521;01/01/2026;A;10;\n701;01/01/2026;B;;10\n";
    let report = r
        .analyze_import(&m, import_source("gl.csv", data), s.clone())
        .unwrap();
    let ctrl = Arc::new(JobControl::new());
    assert!(ctrl.cancel());
    assert_eq!(
        with_job(ctrl, || r.commit_import(
            &m,
            import_source("gl.csv", data),
            s.clone(),
            report["sha256"].as_str().unwrap(),
            "Test"
        ))
        .unwrap_err(),
        "JOB_CANCELLED"
    );
    assert!(r
        .import_datasets(&m)
        .unwrap()
        .as_array()
        .unwrap()
        .is_empty());
    let ctrl = Arc::new(JobControl::new());
    let c = ctrl.clone();
    with_job(ctrl, || {
        crate::jobs::commit_barrier()?;
        assert!(!c.cancel());
        Ok(())
    })
    .unwrap();
}
#[test]
fn m38_precommit_balance_is_atomic_and_replayable() {
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut s = import_spec();
    s.format.header_row = 1;
    let data = b"Compte;Date;Libelle;Debit;Credit\n521;01/01/2026;A;10;\n701;01/01/2026;B;;10\n";
    let bal = b"Compte;Debit;Credit\n521;10;0\n701;0;10\n";
    let p = r
        .preview_import_balance(
            &m,
            import_source("gl.csv", data),
            s.clone(),
            import_source("balance.csv", bal),
            ref_spec("balance"),
        )
        .unwrap();
    assert_eq!(p["result"]["differences"], 0);
    assert!(r
        .import_datasets(&m)
        .unwrap()
        .as_array()
        .unwrap()
        .is_empty());
    assert!(r
        .commit_import_reconciled(
            &m,
            import_source("gl.csv", data),
            s.clone(),
            p["glSha"].as_str().unwrap(),
            "Périmètre testé",
            import_source("balance.csv", bal),
            ref_spec("balance"),
            "bad"
        )
        .is_err());
    assert!(r
        .import_datasets(&m)
        .unwrap()
        .as_array()
        .unwrap()
        .is_empty());
    let ds = r
        .commit_import_reconciled(
            &m,
            import_source("gl.csv", data),
            s,
            p["glSha"].as_str().unwrap(),
            "Périmètre testé",
            import_source("balance.csv", bal),
            ref_spec("balance"),
            p["sourceSha"].as_str().unwrap(),
        )
        .unwrap();
    let runs = r.data_runs(&m, &ds).unwrap();
    assert_eq!(runs.as_array().unwrap().len(), 1);
    assert_eq!(
        r.replay_run(&m, &ds, runs[0]["id"].as_str().unwrap())
            .unwrap()["matches"],
        true
    );
}
fn stream_fixture(r: &mut Repository, m: &str, n: usize) -> String {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let header = b"Compte;Date;Libelle;Debit;Credit\n";
    let pair = b"521;01/01/2026;A;100;\n701;01/01/2026;B;;100\n";
    let len = header.len() + pair.len() * (n / 2);
    let stage = r.begin_stage(m, "stream.csv", len).unwrap();
    let mut chunk = header.to_vec();
    let mut seq = 0;
    let mut written = 0;
    for _ in 0..n / 2 {
        chunk.extend_from_slice(pair);
        if chunk.len() >= 524288 {
            let rest = chunk.split_off(524288);
            written = r
                .stage_chunk(m, &stage, seq, STANDARD.encode(&chunk))
                .unwrap();
            seq += 1;
            chunk = rest;
        }
    }
    if !chunk.is_empty() {
        written = r
            .stage_chunk(m, &stage, seq, STANDARD.encode(&chunk))
            .unwrap()
    }
    assert_eq!(written, len);
    stage
}
#[test]
fn m38_stream_commit_and_original() {
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let stage = stream_fixture(&mut r, &m, 30_000);
    let mut s = import_spec();
    s.format.header_row = 1;
    let a = r.analyze_stage(&m, &stage, s.clone()).unwrap();
    assert_eq!(a["records"], 30000);
    assert_eq!(a["debitMinor"], "1500000");
    assert!(r
        .commit_stage(&m, &stage, s.clone(), "bad", "test")
        .is_err());
    assert!(r
        .import_datasets(&m)
        .unwrap()
        .as_array()
        .unwrap()
        .is_empty());
    let ds = r
        .commit_stage(&m, &stage, s, a["sha256"].as_str().unwrap(), "test")
        .unwrap();
    assert_eq!(
        r.import_page(&m, &ds, "521", 0, 50).unwrap()["total"],
        15000
    );
    let info = r.source_chunk_info(&m, &ds).unwrap();
    assert_eq!(info["sha256"], a["sha256"]);
    assert!(info["chunks"].as_u64().unwrap() > 1);
    assert!(r.import_original(&m, &ds).is_err());
    assert!(r.read_source_chunk(&m, &ds, 0).is_ok());
    assert!(r.read_source_chunk("other", &ds, 0).is_err());
    assert!(r.discard_stage(&m, &stage).is_ok());
}
#[test]
#[ignore]
fn m38_stream_benchmark() {
    use std::time::Instant;
    let n: usize = std::env::var("AUDITOS_BENCH_ROWS")
        .unwrap_or("100000".into())
        .parse()
        .unwrap();
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut s = import_spec();
    s.format.header_row = 1;
    let t = Instant::now();
    let stage = stream_fixture(&mut r, &m, n);
    let upload = t.elapsed();
    let t = Instant::now();
    let a = r.analyze_stage(&m, &stage, s.clone()).unwrap();
    let analyze = t.elapsed();
    let t = Instant::now();
    let ds = r
        .commit_stage(&m, &stage, s, a["sha256"].as_str().unwrap(), "benchmark")
        .unwrap();
    let commit = t.elapsed();
    assert_eq!(a["records"], n);
    assert_eq!(a["debitMinor"], (n / 2 * 100).to_string());
    assert_eq!(r.import_page(&m, &ds, "", 0, 50).unwrap()["total"], n);
    assert_eq!(r.source_chunk_info(&m, &ds).unwrap()["sha256"], a["sha256"]);
    let t = Instant::now();
    let analytics = r
        .analytics(
            &m,
            &ds,
            AnalyticsSpec {
                cutoff_days: 7,
                near_days: 3,
                account: "".into(),
            },
        )
        .unwrap();
    assert_eq!(analytics["result"]["records"], n);
    assert_eq!(analytics["result"]["duplicateGroupCount"], 2);
    let analytics_time = t.elapsed();
    println!("stream {n} rows upload={upload:?} analyze={analyze:?} commit={commit:?} analytics={analytics_time:?}");
}
#[test]
fn m38_stream_precommit_and_analytics() {
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let stage = stream_fixture(&mut r, &m, 1000);
    let mut s = import_spec();
    s.format.header_row = 1;
    let report = r.analyze_stage(&m, &stage, s.clone()).unwrap();
    let bal = b"Compte;Debit;Credit\n521;50000;0\n701;0;50000\n";
    let h = report["sha256"].as_str().unwrap();
    let prev = r
        .preview_stage_balance(
            &m,
            &stage,
            s.clone(),
            import_source("balance.csv", bal),
            ref_spec("balance"),
            h,
        )
        .unwrap();
    assert_eq!(prev["result"]["differences"], 0);
    let ds = r
        .commit_stage_reconciled(
            &m,
            &stage,
            s,
            h,
            "test",
            import_source("balance.csv", bal),
            ref_spec("balance"),
            prev["sourceSha"].as_str().unwrap(),
        )
        .unwrap();
    let runs = r.data_runs(&m, &ds).unwrap();
    assert_eq!(
        r.replay_run(&m, &ds, runs[0]["id"].as_str().unwrap())
            .unwrap()["matches"],
        true
    );
    let out = r
        .analytics(
            &m,
            &ds,
            AnalyticsSpec {
                cutoff_days: 7,
                near_days: 3,
                account: "".into(),
            },
        )
        .unwrap();
    assert_eq!(out["result"]["records"], 1000);
    assert_eq!(out["result"]["duplicateGroupCount"], 2);
    assert_eq!(
        r.replay_run(&m, &ds, out["id"].as_str().unwrap()).unwrap()["matches"],
        true
    );
}
#[test]
fn m38_same_xlsx_different_sheet_and_alias() {
    use std::io::{Cursor, Write};
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    let wb = r#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="GL" r:id="r1"/><sheet name="Alias" r:id="r1"/><sheet name="Balance" r:id="r2"/></sheets></workbook>"#;
    let rel = r#"<Relationships><Relationship Id="r1" Type="x/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="r2" Type="x/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#;
    let sheet = |rows: Vec<Vec<&str>>| {
        let mut x = String::from("<worksheet><sheetData>");
        for (i, row) in rows.iter().enumerate() {
            x.push_str(&format!("<row r=\"{}\">", i + 1));
            for (j, v) in row.iter().enumerate() {
                x.push_str(&format!(
                    "<c r=\"{}{}\" t=\"inlineStr\"><is><t>{}</t></is></c>",
                    (b'A' + j as u8) as char,
                    i + 1,
                    v
                ));
            }
            x.push_str("</row>")
        }
        x.push_str("</sheetData></worksheet>");
        x
    };
    let gl = sheet(vec![
        vec!["Compte", "Date", "Libelle", "Debit", "Credit"],
        vec!["521", "01/01/2026", "A", "10", ""],
        vec!["701", "01/01/2026", "B", "", "10"],
    ]);
    let bal = sheet(vec![
        vec!["Compte", "Debit", "Credit"],
        vec!["521", "10", "0"],
        vec!["701", "0", "10"],
    ]);
    for (name, body) in [
        ("xl/workbook.xml", wb),
        ("xl/_rels/workbook.xml.rels", rel),
        ("xl/worksheets/sheet1.xml", &gl),
        ("xl/worksheets/sheet2.xml", &bal),
    ] {
        z.start_file(name, options).unwrap();
        z.write_all(body.as_bytes()).unwrap()
    }
    let bytes = z.finish().unwrap().into_inner();
    let mut s = import_spec();
    s.format.header_row = 1;
    let report = r
        .analyze_import(&m, import_source("same.xlsx", &bytes), s.clone())
        .unwrap();
    let ds = r
        .commit_import(
            &m,
            import_source("same.xlsx", &bytes),
            s,
            report["sha256"].as_str().unwrap(),
            "test",
        )
        .unwrap();
    let mut rs = ref_spec("balance");
    rs.format.sheet = Some("Alias".into());
    assert_eq!(
        r.reconcile(&m, &ds, import_source("renamed.xlsx", &bytes), rs.clone())
            .unwrap_err(),
        "RECON_CIRCULAR_SOURCE"
    );
    rs.format.sheet = Some("Balance".into());
    let result = r
        .reconcile(&m, &ds, import_source("same.xlsx", &bytes), rs)
        .unwrap();
    assert_eq!(result["result"]["differences"], 0);
}
#[test]
fn m38_cancel_during_stream_insert_preserves_stage() {
    use std::sync::Arc;
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let stage = stream_fixture(&mut r, &m, 30_000);
    let mut s = import_spec();
    s.format.header_row = 1;
    let a = r.analyze_stage(&m, &stage, s.clone()).unwrap();
    let job = Arc::new(JobControl::new());
    let other = job.clone();
    let watcher = std::thread::spawn(move || {
        let t = std::time::Instant::now();
        while t.elapsed() < std::time::Duration::from_secs(30) {
            // first scan parse+normalization ~60k, second scan then inserts
            if other.status()["processed"].as_u64().unwrap_or(0) > 65000 {
                return other.cancel();
            }
            std::thread::sleep(std::time::Duration::from_millis(1))
        }
        false
    });
    let result = with_job(job, || {
        r.commit_stage(&m, &stage, s, a["sha256"].as_str().unwrap(), "cancel")
    });
    assert!(watcher.join().unwrap());
    assert_eq!(result.unwrap_err(), "JOB_CANCELLED");
    assert!(r
        .import_datasets(&m)
        .unwrap()
        .as_array()
        .unwrap()
        .is_empty());
    assert_eq!(
        r.inspect_stage(
            &m,
            &stage,
            ImportFormat {
                header_row: 1,
                ..import_format()
            }
        )
        .unwrap()["records"],
        30000
    );
    r.discard_stage(&m, &stage).unwrap();
}
#[test]
fn m38_normalized_export_scope_and_formula_neutralization() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut s = import_spec();
    s.format.header_row = 1;
    let data = b"Compte;Date;Libelle;Debit;Credit\n521;01/01/2026;=1+1;10;\n701;01/01/2026;B;;10\n";
    let a = r
        .analyze_import(&m, import_source("gl.csv", data), s.clone())
        .unwrap();
    let ds = r
        .commit_import(
            &m,
            import_source("gl.csv", data),
            s,
            a["sha256"].as_str().unwrap(),
            "test",
        )
        .unwrap();
    let out = r.export_import_page(&m, &ds, "521", 0).unwrap();
    let text = String::from_utf8(
        STANDARD
            .decode(out["contentBase64"].as_str().unwrap())
            .unwrap(),
    )
    .unwrap();
    assert!(text.contains("debit_minor"));
    assert!(text.contains("'=1+1"));
    assert!(!text.contains(";701;"));
    assert_eq!(out["rows"], 1);
    assert!(r.export_import_page("other", &ds, "", 0).is_err());
}
#[test]
fn m38_service_is_send_for_background_worker() {
    fn check<T: Send>() {}
    check::<LocalService>();
}

fn m39_upload(r: &mut Repository, m: &str, name: &str, bytes: &[u8]) -> String {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let stage = r.begin_stage(m, name, bytes.len()).unwrap();
    for (seq, part) in bytes.chunks(524288).enumerate() {
        r.stage_chunk(m, &stage, seq, STANDARD.encode(part))
            .unwrap();
    }
    stage
}

#[test]
fn m39_csv_physical_provenance_both_paths() {
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut s = import_spec();
    s.format.header_row = 1;
    for (i, sep) in ["\n", "\r\n", "\r"].iter().enumerate() {
        let csv=format!("Compte;Date;Libelle;Debit;Credit{sep}521;01/01/2026;\"A{sep}B\";10;{sep}{sep}701;01/01/2026;C;;10{sep}");
        let name = format!("physical-{i}.csv");
        let src = || import_source(&name, csv.as_bytes());
        let a = r.analyze_import(&m, src(), s.clone()).unwrap();
        assert_eq!(a["status"], "validated_unreconciled");
        assert_eq!(a["preview"][0]["sourceRow"], 2);
        assert_eq!(a["preview"][1]["sourceRow"], 5);
        assert_eq!(a["preview"][1]["sourceRecord"], 3);
        let stage = m39_upload(&mut r, &m, &name, csv.as_bytes());
        let b = r.analyze_stage(&m, &stage, s.clone()).unwrap();
        assert_eq!(a["preview"], b["preview"]);
        assert_eq!(
            r.inspect_stage(&m, &stage, s.format.clone()).unwrap()["preview"][1]["sourceRow"],
            5
        );
        // Different sources per iteration; same original cannot be committed twice.
        let ds = if i == 0 {
            r.discard_stage(&m, &stage).unwrap();
            r.commit_import(&m, src(), s.clone(), a["sha256"].as_str().unwrap(), "test")
                .unwrap()
        } else {
            r.commit_stage(&m, &stage, s.clone(), b["sha256"].as_str().unwrap(), "test")
                .unwrap()
        };
        let rows = r.import_page(&m, &ds, "", 0, 50).unwrap();
        assert_eq!(rows["rows"][1]["sourceRow"], 5);
        assert_eq!(rows["rows"][1]["sourceRecord"], 3);
        let run = r
            .analytics(
                &m,
                &ds,
                AnalyticsSpec {
                    cutoff_days: 7,
                    near_days: 3,
                    account: "".into(),
                },
            )
            .unwrap();
        assert_eq!(run["result"]["cutoffRows"][1]["sourceRow"], 5);
    }
    // Header after two blank physical lines (record number 1).
    let raw=b"\r\n\r\nCompte;Date;Libelle;Debit;Credit\r\n521;01/01/2026;A;10;\r\n701;01/01/2026;B;;10\r\n";
    s.format.header_row = 3;
    let a = r
        .analyze_import(&m, import_source("header.csv", raw), s.clone())
        .unwrap();
    assert_eq!(a["preview"][0]["sourceRow"], 4);
    let stage = m39_upload(&mut r, &m, "header.csv", raw);
    assert_eq!(
        r.analyze_stage(&m, &stage, s).unwrap()["preview"],
        a["preview"]
    );
    r.discard_stage(&m, &stage).unwrap();
}

#[test]
fn m39_physical_line_at_stream_chunk_boundary() {
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut s = import_spec();
    s.format.header_row = 1;
    let mut raw = b"Compte;Date;Libelle;Debit;Credit\r\n".to_vec();
    let blanks = 524287 - raw.len();
    raw.resize(524287, b'\n');
    raw.extend_from_slice(b"\r\n521;01/01/2026;A;10;\r\n701;01/01/2026;B;;10\r\n");
    let a = r
        .analyze_import(&m, import_source("boundary.csv", &raw), s.clone())
        .unwrap();
    let stage = m39_upload(&mut r, &m, "boundary.csv", &raw);
    let b = r.analyze_stage(&m, &stage, s).unwrap();
    assert_eq!(a["preview"], b["preview"]);
    assert_eq!(a["preview"][0]["sourceRow"], blanks + 3);
    assert_eq!(a["preview"][0]["sourceRecord"], 2);
}
#[test]
fn m39_pending_cleanup_idempotent_and_scoped() {
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let stage = m39_upload(
        &mut r,
        &m,
        "orphan.csv",
        b"Compte;Date;Libelle;Debit;Credit\n",
    );
    assert_eq!(r.pending_stage(&m).unwrap()["id"], stage);
    assert!(r.pending_stage("foreign").is_err());
    assert!(r.discard_stage("foreign", &stage).is_err());
    r.discard_stage(&m, &stage).unwrap();
    r.discard_stage(&m, &stage).unwrap();
    assert!(r.pending_stage(&m).unwrap().is_null());
    let new = m39_upload(&mut r, &m, "new.csv", b"a;b\n");
    assert_ne!(new, stage);
    r.discard_stage(&m, &stage).unwrap();
    assert_eq!(r.pending_stage(&m).unwrap()["id"], new);
}

#[test]
fn m39_diverse_analytics_exact_on_disk() {
    m39_diverse_fixture(100_000);
}
fn m39_diverse_fixture(n: usize) {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::time::Instant;
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let mut s = import_spec();
    s.format.header_row = 1;
    s.journal = Some(5);
    s.sequence_ref = Some(6);
    let t = Instant::now();
    let header = b"Compte;Date;Libelle;Debit;Credit;Journal;Piece\n";
    let pair = |i: usize| {
        format!(
            "521;01/01/2026;Piece D {i};100;;BQ;{}\n701;02/01/2026;Piece C {i};;100;VE;{}\n",
            i * 2 + 1,
            i * 2 + 1
        )
    };
    let size = header.len() + (0..n / 2).map(|i| pair(i).len()).sum::<usize>();
    let stage = r.begin_stage(&m, "diverse.csv", size).unwrap();
    let mut chunk = header.to_vec();
    let mut seq = 0;
    for i in 0..n / 2 {
        chunk.extend_from_slice(pair(i).as_bytes());
        if chunk.len() >= 524288 {
            let rest = chunk.split_off(524288);
            r.stage_chunk(&m, &stage, seq, STANDARD.encode(&chunk))
                .unwrap();
            chunk = rest;
            seq += 1;
        }
    }
    if !chunk.is_empty() {
        assert_eq!(
            r.stage_chunk(&m, &stage, seq, STANDARD.encode(&chunk))
                .unwrap(),
            size
        );
    }
    let upload = t.elapsed();
    let t = Instant::now();
    let a = r.analyze_stage(&m, &stage, s.clone()).unwrap();
    let analyze = t.elapsed();
    let t = Instant::now();
    let ds = r
        .commit_stage(
            &m,
            &stage,
            s,
            a["sha256"].as_str().unwrap(),
            "fixture diversifiee",
        )
        .unwrap();
    let commit = t.elapsed();
    let t = Instant::now();
    let run = r
        .analytics(
            &m,
            &ds,
            AnalyticsSpec {
                cutoff_days: 7,
                near_days: 3,
                account: "".into(),
            },
        )
        .unwrap();
    let analytics = t.elapsed();
    assert_eq!(run["result"]["records"], n);
    assert_eq!(run["result"]["debitMinor"], (n / 2 * 100).to_string());
    assert_eq!(run["result"]["creditMinor"], (n / 2 * 100).to_string());
    assert_eq!(run["result"]["duplicateGroupCount"], 0);
    assert_eq!(run["result"]["sequenceGapCount"], n - 2);
    assert_eq!(
        run["result"]["sequenceGaps"].as_array().unwrap().len(),
        (n - 2).min(20_000)
    );
    assert_eq!(run["result"]["cutoffCount"], n);
    assert_eq!(run["result"]["nearPairCount"], 0);
    assert_eq!(
        r.conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name LIKE 'analysis_work_%'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    let replay = r.replay_run(&m, &ds, run["id"].as_str().unwrap()).unwrap();
    assert_eq!(replay["matches"], true);
    println!("diverse {n}: upload={upload:?} analyze={analyze:?} commit={commit:?} analytics={analytics:?}");
}
#[test]
#[ignore]
fn m39_diverse_benchmark() {
    let n = std::env::var("AUDITOS_BENCH_ROWS")
        .unwrap_or("1000000".into())
        .parse()
        .unwrap();
    m39_diverse_fixture(n);
}

#[test]
fn m39_cancel_analytics_rolls_back_encrypted_workspace() {
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let stage = stream_fixture(&mut r, &m, 30_000);
    let mut s = import_spec();
    s.format.header_row = 1;
    let a = r.analyze_stage(&m, &stage, s.clone()).unwrap();
    let ds = r
        .commit_stage(&m, &stage, s, a["sha256"].as_str().unwrap(), "test")
        .unwrap();
    let job = std::sync::Arc::new(JobControl::new());
    let other = job.clone();
    let watcher = std::thread::spawn(move || {
        let t = std::time::Instant::now();
        while t.elapsed() < std::time::Duration::from_secs(20) {
            if other.status()["processed"].as_u64().unwrap_or(0) > 1000 {
                return other.cancel();
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        false
    });
    let spec = AnalyticsSpec {
        cutoff_days: 7,
        near_days: 3,
        account: "".into(),
    };
    let result = with_job(job, || r.analytics(&m, &ds, spec.clone()));
    assert!(watcher.join().unwrap());
    assert_eq!(result.unwrap_err(), "JOB_CANCELLED");
    assert_eq!(
        r.conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name LIKE 'analysis_work_%'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    assert_eq!(
        r.conn
            .query_row("SELECT count(*) FROM data_run", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        r.analytics(&m, &ds, spec).unwrap()["result"]["records"],
        30000
    );
}

#[test]
fn m39_migrate_v5_preserves_legacy_provenance_and_replay() {
    let (d, mut r) = setup();
    let (m, ds) = analysis_fixture(&mut r);
    let original = r.import_original(&m, &ds).unwrap();
    let run = r
        .analytics(
            &m,
            &ds,
            AnalyticsSpec {
                cutoff_days: 7,
                near_days: 3,
                account: "".into(),
            },
        )
        .unwrap();
    let id = run["id"].as_str().unwrap().to_string();
    // Recreate v5 schema and metadata on a synthetic copy; original rows/bytes unchanged.
    r.conn.execute_batch("DROP TABLE mission_letter; DROP TABLE m4_compare_row; DROP TABLE m4_compare; DROP TABLE m4_record; DROP TABLE m4_binding; DROP TABLE m4_catalogue; DROP TABLE materiality_version; DROP TABLE entity_assessment; DROP TRIGGER import_dataset_no_update; UPDATE import_dataset SET report_json=json_set(report_json,'$.ruleVersion','gl-native-v1'); CREATE TRIGGER import_dataset_no_update BEFORE UPDATE ON import_dataset BEGIN SELECT RAISE(ABORT,'DATASET_IMMUTABLE'); END; ALTER TABLE import_entry DROP COLUMN source_record; PRAGMA user_version=5;").unwrap();
    // Existing v2 analytics results have the same canonical grouping semantics.
    r.conn.execute_batch("DROP TRIGGER data_run_no_update; UPDATE data_run SET rule_version='m3-analysis-v2'; CREATE TRIGGER data_run_no_update BEFORE UPDATE ON data_run BEGIN SELECT RAISE(ABORT,'DATA_RUN_IMMUTABLE'); END;").unwrap();
    drop(r);
    let mut r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    assert_eq!(
        r.import_datasets(&m).unwrap()[0]["sourceRowKind"],
        "legacy_record"
    );
    assert!(r.import_page(&m, &ds, "", 0, 50).unwrap()["rows"][0]["sourceRecord"].is_null());
    assert_eq!(
        r.import_original(&m, &ds).unwrap()["sha256"],
        original["sha256"]
    );
    assert_eq!(r.replay_run(&m, &ds, &id).unwrap()["matches"], true);
}

fn planning_document(r: &mut Repository, client: &str) -> String {
    use base64::{engine::general_purpose::STANDARD, Engine};
    r.add_document(
        client,
        DocumentInput {
            file_name: "Justificatif-fictif.pdf".into(),
            content_base64: STANDARD.encode(b"%PDF-1.4\n% fixture M4 fictive\n%%EOF\n"),
            series_id: None,
        },
    )
    .unwrap()
}
fn knowledge_input(doc: &str) -> AssessmentInput {
    AssessmentInput {
        activity: "Distribution fictive".into(),
        governance: "Conseil fictif".into(),
        process_summary: "Achats, ventes, stocks".into(),
        information_systems: "ERP fictif".into(),
        legal_context: "Cadre vérifié par l'auditeur".into(),
        key_changes: "Aucun changement signalé".into(),
        evidence_ids: vec![doc.into()],
        state: "documented".into(),
        rationale: "Entretien et pièces fictifs".into(),
    }
}
fn materiality_input(doc: &str, assessment_version: i64) -> MaterialityInput {
    MaterialityInput {
        base_type: "revenue".into(),
        base_minor: "250000000".into(),
        global_rate: "0.8".into(),
        performance_rate: "65".into(),
        trivial_rate: "4".into(),
        rationale: "Hypothèses de test seulement, non normatives".into(),
        evidence_ids: vec![doc.into()],
        assessment_version,
    }
}
#[test]
fn m4_exact_golden_materiality_and_rate_bounds() {
    let mut i = materiality_input("doc", 1);
    assert_eq!(
        planning::calculate(&i).unwrap(),
        (2_000_000, 1_300_000, 80_000)
    );
    i.base_minor = "9007199254740993".into();
    i.global_rate = "100".into();
    i.performance_rate = "50".into();
    i.trivial_rate = "0".into();
    assert_eq!(
        planning::calculate(&i).unwrap(),
        (9007199254740993, 4503599627370497, 0)
    );
    i.base_minor = "9223372036854775807".into();
    i.performance_rate = "100".into();
    assert_eq!(
        planning::calculate(&i).unwrap(),
        (9223372036854775807, 9223372036854775807, 0)
    );
    for rate in ["-1", "NaN", "1e2", "0.00001", "100.0001", "1.", "", "1,5"] {
        i.global_rate = rate.into();
        assert!(planning::calculate(&i).is_err(), "{rate}");
    }
    i.global_rate = "100".into();
    i.base_minor = "1".into();
    i.performance_rate = "0.1".into();
    assert!(planning::calculate(&i).is_err());
}
#[test]
fn m4_versions_evidence_mission_scope_and_staleness() {
    let (d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let c = r.snapshot().unwrap().clients[0].id.clone();
    let doc = planning_document(&mut r, &c);
    assert_eq!(
        r.planning_detail(&m).unwrap()["assessments"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        r.save_materiality(&m, 0, materiality_input(&doc, 1))
            .unwrap_err(),
        "M4_ASSESSMENT_REQUIRED"
    );
    let mut other = client();
    other.code = "OTHER".into();
    let other_id = r.add_client(other).unwrap();
    let foreign = planning_document(&mut r, &other_id);
    assert_eq!(
        r.save_assessment(&m, 0, knowledge_input(&foreign))
            .unwrap_err(),
        "M4_EVIDENCE_SCOPE"
    );
    let mut incomplete = knowledge_input(&doc);
    incomplete.activity.clear();
    assert!(r.save_assessment(&m, 0, incomplete.clone()).is_err());
    incomplete.state = "draft".into();
    let v = r.save_assessment(&m, 0, incomplete).unwrap();
    assert_eq!(v["assessments"][0]["content"]["state"], "draft");
    assert!(r
        .save_materiality(&m, 0, materiality_input(&doc, 1))
        .is_err());
    assert_eq!(
        r.save_assessment(&m, 0, knowledge_input(&doc)).unwrap_err(),
        "M4_VERSION_CONFLICT"
    );
    r.save_assessment(&m, 1, knowledge_input(&doc)).unwrap();
    let v = r
        .save_materiality(&m, 0, materiality_input(&doc, 2))
        .unwrap();
    assert_eq!(v["materiality"][0]["content"]["globalMinor"], "2000000");
    assert_eq!(
        v["materiality"][0]["content"]["performanceMinor"],
        "1300000"
    );
    assert_eq!(v["materiality"][0]["content"]["evidence"][0]["id"], doc);
    assert_eq!(v["materialityStale"], false);
    assert_eq!(
        r.save_materiality(&m, 0, materiality_input(&doc, 2))
            .unwrap_err(),
        "M4_VERSION_CONFLICT"
    );
    r.save_assessment(&m, 2, knowledge_input(&doc)).unwrap();
    assert_eq!(r.planning_detail(&m).unwrap()["materialityStale"], true);
    assert_eq!(
        r.save_materiality(&m, 1, materiality_input(&doc, 2))
            .unwrap_err(),
        "M4_ASSESSMENT_REQUIRED"
    );
    r.save_materiality(&m, 1, materiality_input(&doc, 3))
        .unwrap();
    assert_eq!(r.planning_detail(&m).unwrap()["materialityStale"], false);
    assert!(r
        .conn
        .execute("UPDATE materiality_version SET content_json='{}'", [])
        .is_err());
    assert!(r.conn.execute("DELETE FROM entity_assessment", []).is_err());
    assert!(r.planning_detail("foreign-mission").is_err());
    drop(r);
    let r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    let v = r.planning_detail(&m).unwrap();
    assert_eq!(v["assessments"].as_array().unwrap().len(), 3);
    assert_eq!(v["materiality"].as_array().unwrap().len(), 2);
    assert!(!r
        .events()
        .unwrap()
        .iter()
        .filter(|e| e.mission_id.as_deref() == Some(&m))
        .collect::<Vec<_>>()
        .is_empty());
}
#[test]
fn m4_v6_migration_preserves_import_and_draft_guard() {
    let (d, mut r) = setup();
    let (m, ds) = analysis_fixture(&mut r);
    let before = r.import_original(&m, &ds).unwrap()["sha256"].clone();
    r.conn
        .execute_batch(
            "DROP TABLE mission_letter; DROP TABLE m4_compare_row; DROP TABLE m4_compare; DROP TABLE m4_record; DROP TABLE m4_binding; DROP TABLE m4_catalogue; DROP TABLE materiality_version; DROP TABLE entity_assessment; PRAGMA user_version=6;",
        )
        .unwrap();
    drop(r);
    let mut r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    assert_eq!(r.import_original(&m, &ds).unwrap()["sha256"], before);
    assert_eq!(
        r.planning_detail(&m).unwrap()["materiality"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    let c = r.snapshot().unwrap().clients[0].id.clone();
    let mut i = mission(c.clone(), r.actor_id.clone());
    i.reference = "DRAFT-M4".into();
    i.mandate = "M-02".into();
    let draft = r.create_mission(i).unwrap();
    let doc = planning_document(&mut r, &c);
    assert_eq!(
        r.save_assessment(&draft, 0, knowledge_input(&doc))
            .unwrap_err(),
        "BUSINESS_MISSION_NOT_ACTIVE"
    );
}

#[test]
fn m42_candidate_versions_controls_question_programme() {
    use serde_json::{json, Value};
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let c = r.snapshot().unwrap().clients[0].id.clone();
    let doc = planning_document(&mut r, &c);
    r.save_assessment(&m, 0, knowledge_input(&doc)).unwrap();
    r.save_materiality(&m, 0, materiality_input(&doc, 1))
        .unwrap();
    let catalogue = r.methodology_catalogue(&m).unwrap();
    assert_eq!(catalogue["data"]["manifest"]["counts"]["risks"], 255);
    let hash = catalogue["sha256"].as_str().unwrap();
    assert_eq!(
        r.bind_methodology(&m, hash, "Test fictif", false)
            .unwrap_err(),
        "M4_CANDIDATE_ACK_REQUIRED"
    );
    assert!(r.bind_methodology(&m, "wrong", "Test", true).is_err());
    r.bind_methodology(&m, hash, "Usage candidat de test uniquement", true)
        .unwrap();
    assert!(r.bind_methodology(&m, hash, "Test", true).is_err());
    let change = |r: &mut Repository, v, x: Value| {
        r.methodology_change(&m, v, serde_json::from_value(x).unwrap())
    };
    change(
        &mut r,
        0,
        json!({"kind":"scope","cycleIds":["GOU"],"rationale":"Périmètre fictif"}),
    )
    .unwrap();
    let risk = json!({"kind":"risk","entityId":null,"templateId":"STD-R-GOU-001","cycleId":"GOU","scope":"financial_statements","title":"Risque fictif","description":"Description test","assertionIds":[],"accounts":[],"datasetId":null,"likelihood":"medium","impact":"high","residual":"medium","significant":true,"state":"evaluated","rationale":"Décision fictive","evidenceIds":[doc]});
    let rec = change(&mut r, 1, risk.clone()).unwrap();
    let rid = rec["id"].as_str().unwrap();
    assert!(change(&mut r, 1, risk.clone()).is_err());
    assert!(change(&mut r, 2, risk.clone()).is_err());
    let ctrl=change(&mut r,2,json!({"kind":"control","entityId":null,"templateId":"STD-C-GOU-001-A","title":"Contrôle fictif","riskIds":[rid],"owner":"Direction","frequency":"Annuel","design":"adequate","effectiveness":"not_tested","conclusion":"Observation fictive","evidenceIds":[doc]})).unwrap();
    let cid = ctrl["id"].as_str().unwrap();
    assert_eq!(r.methodology_detail(&m).unwrap()["pendingRiskIds"][0], rid);
    let q = json!({"kind":"question","controlId":cid,"questionId":"STD-Q-GOU-001-A1","response":"Oui","comment":"Entretien fictif","evidenceIds":[doc]});
    change(&mut r, 3, q).unwrap();
    let mut updated = risk.clone();
    updated["entityId"] = json!(rid);
    change(&mut r, 4, updated.clone()).unwrap();
    let actor = r.actor_id.clone();
    let p = json!({"kind":"procedure","entityId":null,"templateId":"STD-P-GOU-001-CT","title":"Procédure fictive","riskIds":[rid],"assigneeId":actor,"objective":"Vérifier","method":"Inspection","rationale":"Motif fictif","state":"planned","datasetId":null,"runId":null});
    let pr = change(&mut r, 5, p).unwrap();
    assert_eq!(
        r.methodology_detail(&m).unwrap()["uncoveredRiskIds"],
        json!([])
    );
    change(&mut r, 6, updated).unwrap();
    let detail = r.methodology_detail(&m).unwrap();
    assert_eq!(detail["uncoveredRiskIds"][0], rid);
    assert_eq!(
        detail["records"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["id"] == pr["id"])
            .unwrap()["stale"],
        true
    );
    assert_eq!(
        r.methodology_history(&m, "risk", rid, 8)
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert!(r
        .conn
        .execute("UPDATE m4_record SET content_json='{}'", [])
        .is_err());
    assert!(r.methodology_detail("not-my-mission").is_err());
}

#[test]
fn m43_exact_comparison_missing_distinct_from_zero() {
    use serde_json::json;
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let c = r.snapshot().unwrap().clients[0].id.clone();
    let mut prior = mission(c, r.actor_id.clone());
    prior.reference = "CAC-2025-01".into();
    prior.period_start = "2025-01-01".into();
    prior.period_end = "2025-12-31".into();
    let p = r.create_mission(prior).unwrap();
    r.decide(
        &p,
        DecisionInput {
            independence: "clear".into(),
            conflict: "clear".into(),
            decision: "accept".into(),
            rationale: "Fictif".into(),
        },
    )
    .unwrap();
    let add = |r: &mut Repository, m: &str, bytes: &[u8]| {
        let report = r
            .analyze_import(m, import_source("gl.csv", bytes), import_spec())
            .unwrap();
        r.commit_import(
            m,
            import_source("gl.csv", bytes),
            import_spec(),
            report["sha256"].as_str().unwrap(),
            "Balance absente",
        )
        .unwrap()
    };
    let n = add(&mut r, &m, CSV_GL);
    let old=add(&mut r,&p,b"Cabinet fictif\nExercice 2025\nCompte;Date;Libelle;Debit;Credit\n001;01/01/2025;Fictif;9007199254740992;\n702;01/01/2025;Fictif;;9007199254740992\n");
    assert!(r.compare_movements(&m, &n, &m, &n, "Fictif").is_err());
    assert_eq!(r.comparison_candidates(&m).unwrap()[0]["missionId"], p);
    let res = r
        .compare_movements(&m, &n, &p, &old, "Périmètre fictif")
        .unwrap();
    let run = res["id"].as_str().unwrap();
    let page = r.comparison_page(&m, run, "", 2).unwrap();
    assert_eq!(page["rows"][0]["netDelta"], "1");
    assert_eq!(page["rows"][1]["presence"], "current_only");
    assert_eq!(page["rows"][1]["priorNet"], json!(null));
    assert_eq!(page["rows"][1]["netDelta"], json!(null));
    let next = r.comparison_page(&m, run, "701", 2).unwrap();
    assert_eq!(next["rows"][0]["presence"], "prior_only");
    assert_eq!(next["rows"][0]["currentNet"], json!(null));
    assert_eq!(r.comparison_list(&m).unwrap().as_array().unwrap().len(), 1);
    assert!(r.comparison_page(&p, run, "", 2).is_err());
}

#[test]
fn m42_v7_migration_preserves_materiality_and_import() {
    let (d, mut r) = setup();
    let (m, ds) = analysis_fixture(&mut r);
    let c = r.snapshot().unwrap().clients[0].id.clone();
    let doc = planning_document(&mut r, &c);
    r.save_assessment(&m, 0, knowledge_input(&doc)).unwrap();
    let detail = r
        .save_materiality(&m, 0, materiality_input(&doc, 1))
        .unwrap();
    let original = r.import_original(&m, &ds).unwrap()["sha256"].clone();
    r.conn.execute_batch("DROP TABLE mission_letter; DROP TABLE m4_compare_row; DROP TABLE m4_compare; DROP TABLE m4_record; DROP TABLE m4_binding; DROP TABLE m4_catalogue; PRAGMA user_version=7;").unwrap();
    drop(r);
    let mut r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    assert_eq!(r.planning_detail(&m).unwrap(), detail);
    assert_eq!(r.import_original(&m, &ds).unwrap()["sha256"], original);
    assert_eq!(
        r.conn
            .query_row("PRAGMA user_version", [], |q| q.get::<_, i64>(0))
            .unwrap(),
        9
    );
    assert_eq!(r.methodology_detail(&m).unwrap()["revision"], 0);
}

#[test]
fn m44_comparison_excludes_overlap_and_touching_days() {
    let (_d, mut r) = setup();
    let c = r.add_client(client()).unwrap();
    let actor = r.actor_id.clone();
    let mut create = |reference: &str, start: &str, end: &str| {
        let mut i = mission(c.clone(), actor.clone());
        i.reference = reference.into();
        i.period_start = start.into();
        i.period_end = end.into();
        i.due_date = "2028-01-01".into();
        let m = r.create_mission(i).unwrap();
        r.decide(
            &m,
            DecisionInput {
                independence: "clear".into(),
                conflict: "clear".into(),
                decision: "accept".into(),
                rationale: "Fictif".into(),
            },
        )
        .unwrap();
        m
    };
    let n = create("LONG-N", "2026-01-01", "2027-03-31");
    let p = create("LONG-P", "2025-01-01", "2026-03-31");
    let t = create("TOUCH-N", "2026-01-01", "2027-01-01");
    let tp = create("TOUCH-P", "2025-01-01", "2026-01-01");
    let ok = create("NORMAL-N", "2026-01-01", "2026-12-31");
    let op = create("NORMAL-P", "2025-01-01", "2025-12-31");
    for (a, b) in [(&n, &p), (&t, &tp)] {
        assert!(!r
            .comparison_candidates(a)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["missionId"] == *b));
        assert_eq!(
            r.compare_movements(a, "no-dataset", b, "no-dataset", "Fictif")
                .unwrap_err(),
            "M4_COMPARE_SCOPE"
        );
    }
    assert!(r
        .comparison_candidates(&ok)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["missionId"] == op));
}

#[test]
fn m44_comparison_progress_is_exact_across_chunks_and_periods() {
    use std::sync::Arc;
    let (_d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let c = r.snapshot().unwrap().clients[0].id.clone();
    let mut p = mission(c, r.actor_id.clone());
    p.reference = "PRIOR".into();
    p.period_start = "2025-01-01".into();
    p.period_end = "2025-12-31".into();
    let p = r.create_mission(p).unwrap();
    r.decide(
        &p,
        DecisionInput {
            independence: "clear".into(),
            conflict: "clear".into(),
            decision: "accept".into(),
            rationale: "Fictif".into(),
        },
    )
    .unwrap();
    let add = |r: &mut Repository, m: &str, y: u32, count: usize| {
        let mut csv = "Cabinet fictif\nExercice\nCompte;Date;Libelle;Debit;Credit\n".to_string();
        for i in 0..count / 2 {
            csv.push_str(&format!(
                "001;01/01/{y};Débit {i};1;\n701;01/01/{y};Crédit {i};;1\n"
            ));
        }
        let src = || import_source("gl.csv", csv.as_bytes());
        let report = r.analyze_import(m, src(), import_spec()).unwrap();
        r.commit_import(
            m,
            src(),
            import_spec(),
            report["sha256"].as_str().unwrap(),
            "Balance absente",
        )
        .unwrap()
    };
    let n = add(&mut r, &m, 2026, 8200);
    let old = add(&mut r, &p, 2025, 4100);
    let job = Arc::new(JobControl::new());
    with_job(job.clone(), || {
        r.compare_movements(&m, &n, &p, &old, "Fictif")
    })
    .unwrap();
    assert_eq!(job.status()["processed"], 12300);
}

#[test]
fn m44_binding_versions_match_in_snapshot_and_after_reopen() {
    let (d, mut r) = setup();
    let m = active_import_mission(&mut r);
    assert_eq!(
        r.snapshot().unwrap().missions[0].methodology_version,
        "non épinglé"
    );
    let catalog = r.methodology_catalogue(&m).unwrap();
    r.bind_methodology(&m, catalog["sha256"].as_str().unwrap(), "Fictif", true)
        .unwrap();
    let expected = catalog["data"]["manifest"]["pack_version"]
        .as_str()
        .unwrap();
    let check = |r: &Repository| {
        let snap = r.snapshot().unwrap();
        assert_eq!(snap.missions[0].methodology_version, expected);
        assert_eq!(snap.missions[0].pack_version, expected);
        assert_eq!(
            r.methodology_detail(&m).unwrap()["binding"]["version"],
            expected
        );
        let stored: (String, String) = r
            .conn
            .query_row(
                "SELECT pack_version,methodology_version FROM mission WHERE id=?",
                [&m],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(stored, (expected.into(), expected.into()));
    };
    check(&r);
    drop(r);
    let r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    check(&r);
}

#[test]
fn m21_projects_are_scoped_versioned_and_both_formats_reopen() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::io::Read;
    let (d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let c = r.snapshot().unwrap().clients[0].id.clone();
    let mut refused = mission(c.clone(), r.actor_id.clone());
    refused.reference = "REFUS".into();
    refused.mandate = "M-2".into();
    let refused = r.create_mission(refused).unwrap();
    let input = LetterInput {
        template_id: "acceptance".into(),
        letter_date: "2026-12-24".into(),
        recipient: "Direction & associés <test>".into(),
        details: "Honoraires à convenir. Échéance à confirmer.".into(),
    };
    assert_eq!(
        r.preview_letter(&refused, &input).unwrap_err(),
        "LETTER_DECISION_REQUIRED"
    );
    r.decide(
        &refused,
        DecisionInput {
            independence: "issue".into(),
            conflict: "clear".into(),
            decision: "decline".into(),
            rationale: "Confidentiel INTERNE".into(),
        },
    )
    .unwrap();
    assert_eq!(
        r.generate_letter(&refused, &input).unwrap_err(),
        "LETTER_TEMPLATE_STATE"
    );
    let refusal = LetterInput {
        template_id: "decline".into(),
        ..input.clone()
    };
    let preview = r.preview_letter(&refused, &refusal).unwrap();
    assert!(!preview.to_string().contains("Confidentiel INTERNE"));
    assert!(r.generate_letter(&refused, &refusal).is_ok());
    assert!(!r
        .letter_templates(&m)
        .unwrap()
        .to_string()
        .contains("engagement_contractual"));
    assert!(r
        .generate_letter(
            &m,
            &LetterInput {
                template_id: "engagement_contractual".into(),
                ..input.clone()
            }
        )
        .is_err());
    assert!(r
        .generate_letter(
            &m,
            &LetterInput {
                recipient: "🧪".into(),
                ..input.clone()
            }
        )
        .is_err());
    assert!(r.list_letters(&m).unwrap().as_array().unwrap().is_empty());
    let first = r.generate_letter(&m, &input).unwrap();
    let id = first["id"].as_str().unwrap().to_string();
    assert_eq!(first["version"], 1);
    assert_eq!(r.generate_letter(&m, &input).unwrap()["version"], 2);
    let pdf = r.letter_content(&m, &id, "pdf").unwrap();
    let docx = r.letter_content(&m, &id, "docx").unwrap();
    let pdf_bytes = STANDARD.decode(&pdf.content_base64).unwrap();
    assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
    assert!(pdf_bytes.ends_with(b"%%EOF\n"));
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(
        STANDARD.decode(&docx.content_base64).unwrap(),
    ))
    .unwrap();
    let mut xml = String::new();
    zip.by_name("word/document.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    assert!(xml.contains("Direction &amp; associés &lt;test&gt;"));
    assert!(xml.contains("PROJET NON SIGNÉ"));
    assert!(!xml.contains("Tests fictifs"));
    roxmltree::Document::parse(&xml).unwrap();
    assert!(r.letter_content(&refused, &id, "pdf").is_err());
    assert!(r.letter_content(&m, &id, "html").is_err());
    assert!(r
        .conn
        .execute("UPDATE mission_letter SET version=7 WHERE id=?", [&id])
        .is_err());
    assert!(r
        .events()
        .unwrap()
        .iter()
        .any(|e| e.action == "mission_letter_generated" && e.target_id == id));
    drop(r);
    let r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    assert_eq!(r.list_letters(&m).unwrap().as_array().unwrap().len(), 2);
    assert_eq!(r.letter_content(&m, &id, "pdf").unwrap().sha256, pdf.sha256);
    assert_eq!(
        r.letter_content(&m, &id, "docx").unwrap().sha256,
        docx.sha256
    );
}

#[test]
fn m21_v8_migration_preserves_existing_decision() {
    let (d, mut r) = setup();
    let m = active_import_mission(&mut r);
    let cat = r.methodology_catalogue(&m).unwrap();
    r.bind_methodology(&m, cat["sha256"].as_str().unwrap(), "Test", true)
        .unwrap();
    r.conn.execute_batch("DROP TABLE mission_letter; UPDATE mission SET pack_version='0.1.0-draft',methodology_version='0.1.0-draft'; PRAGMA user_version=8;").unwrap();
    drop(r);
    let mut r = Repository::open(
        &d.path().join("business.db"),
        &derive_key(&[7; 32]),
        &profile(),
    )
    .unwrap();
    assert_eq!(r.decision(&m).unwrap().unwrap().decision, "accept");
    let snap = r.snapshot().unwrap();
    assert_eq!(
        snap.missions[0].methodology_version,
        cat["data"]["manifest"]["pack_version"].as_str().unwrap()
    );
    let stored: String = r
        .conn
        .query_row(
            "SELECT methodology_version FROM mission WHERE id=?",
            [&m],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(stored, snap.missions[0].methodology_version);
    assert!(r
        .generate_letter(
            &m,
            &LetterInput {
                template_id: "acceptance".into(),
                letter_date: "2026-12-24".into(),
                recipient: "Direction fictive".into(),
                details: "".into()
            }
        )
        .is_ok());
}

#[test]
fn m45_polars_scope_is_checked_before_engine() {
    let (_d, mut r) = setup();
    let mission = active_import_mission(&mut r);
    assert_eq!(r.polars_check(&mission, "missing-dataset", 0).unwrap_err(), "BUSINESS_ACCESS_DENIED");
    assert!(r.polars_check("other-mission", "missing-dataset", 0).is_err());
}

#[test]
fn m45_polars_progress_counts_batches_and_remainder_exactly() {
    use std::sync::Arc;
    let (_d, mut r) = setup();
    let mission = active_import_mission(&mut r);
    let mut csv = String::from("Compte;Date;Libelle;Debit;Credit\n");
    for i in 0..4097 {
        csv.push_str(&format!(
            "001;01/01/2026;Debit {i};1;\n701;01/01/2026;Credit {i};;1\n"
        ));
    }
    let src = || import_source("progress.csv", csv.as_bytes());
    let mut spec = import_spec();
    spec.format.header_row = 1;
    let report = r.analyze_import(&mission, src(), spec.clone()).unwrap();
    let dataset = r.commit_import(
        &mission, src(), spec, report["sha256"].as_str().unwrap(), "Balance absente",
    ).unwrap();
    // Exact 1024 boundary (the audit reproduction), remainder, and one row.
    for (offset, count, debits, credits) in [
        (2, 8192, 4096, 4096),
        (0, 8194, 4097, 4097),
        (8193, 1, 0, 1),
    ] {
        let job = Arc::new(JobControl::new());
        let result = with_job(job.clone(), || {
            r.polars_check_with(&mission, &dataset, offset, |rows| {
                assert_eq!(rows.len(), count);
                assert_eq!(job.status()["processed"], count);
                let mut accounts = Vec::new();
                if debits > 0 {
                    accounts.push(serde_json::json!(["001", debits, debits.to_string(), "0"]));
                }
                accounts.push(serde_json::json!(["701", credits, "0", credits.to_string()]));
                Ok(serde_json::json!({"rows":count,"accounts":accounts}))
            })
        }).unwrap();
        assert_eq!(result["rows"], count);
        assert_eq!(job.status()["processed"], count);
    }
}
