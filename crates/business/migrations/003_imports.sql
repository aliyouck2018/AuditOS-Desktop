CREATE TABLE import_profile (
 id TEXT NOT NULL, firm_id TEXT NOT NULL REFERENCES firm(id), name TEXT NOT NULL COLLATE NOCASE,
 kind TEXT NOT NULL, headers_json TEXT NOT NULL, spec_json TEXT NOT NULL,
 created_by TEXT NOT NULL, PRIMARY KEY(firm_id,id), UNIQUE(firm_id,name),
 FOREIGN KEY(firm_id,created_by) REFERENCES actor(firm_id,id)
);
CREATE TABLE import_dataset (
 id TEXT NOT NULL, firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, version INTEGER NOT NULL,
 file_name TEXT NOT NULL, sha256 TEXT NOT NULL CHECK(length(sha256)=64), source BLOB NOT NULL CHECK(length(source)>0 AND length(source)<=16777216),
 spec_json TEXT NOT NULL, report_json TEXT NOT NULL, row_count INTEGER NOT NULL CHECK(row_count>0),
 debit_minor TEXT NOT NULL, credit_minor TEXT NOT NULL, scale INTEGER NOT NULL, currency TEXT NOT NULL,
 reconciliation_reason TEXT NOT NULL, status TEXT NOT NULL CHECK(status='unreconciled'),
 created_by TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,mission_id,id), UNIQUE(firm_id,mission_id,version), UNIQUE(firm_id,mission_id,sha256,spec_json),
 FOREIGN KEY(firm_id,mission_id) REFERENCES mission(firm_id,id), FOREIGN KEY(firm_id,created_by) REFERENCES actor(firm_id,id)
);
CREATE TABLE import_entry (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, dataset_id TEXT NOT NULL, source_row INTEGER NOT NULL,
 account TEXT NOT NULL, entry_date TEXT NOT NULL, label TEXT NOT NULL, debit_minor INTEGER NOT NULL CHECK(debit_minor>=0), credit_minor INTEGER NOT NULL CHECK(credit_minor>=0),
 PRIMARY KEY(firm_id,mission_id,dataset_id,source_row),
 FOREIGN KEY(firm_id,mission_id,dataset_id) REFERENCES import_dataset(firm_id,mission_id,id)
);
CREATE INDEX import_entry_account ON import_entry(firm_id,mission_id,dataset_id,account,source_row);
CREATE TRIGGER import_dataset_no_update BEFORE UPDATE ON import_dataset BEGIN SELECT RAISE(ABORT,'DATASET_IMMUTABLE'); END;
CREATE TRIGGER import_dataset_no_delete BEFORE DELETE ON import_dataset BEGIN SELECT RAISE(ABORT,'DATASET_IMMUTABLE'); END;
CREATE TRIGGER import_entry_no_update BEFORE UPDATE ON import_entry BEGIN SELECT RAISE(ABORT,'ENTRY_IMMUTABLE'); END;
CREATE TRIGGER import_entry_no_delete BEFORE DELETE ON import_entry BEGIN SELECT RAISE(ABORT,'ENTRY_IMMUTABLE'); END;
CREATE TRIGGER import_profile_no_update BEFORE UPDATE ON import_profile BEGIN SELECT RAISE(ABORT,'PROFILE_IMMUTABLE'); END;
CREATE TRIGGER import_profile_no_delete BEFORE DELETE ON import_profile BEGIN SELECT RAISE(ABORT,'PROFILE_IMMUTABLE'); END;
