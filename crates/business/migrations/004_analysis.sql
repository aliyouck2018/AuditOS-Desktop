ALTER TABLE import_entry ADD COLUMN journal TEXT NOT NULL DEFAULT '';
ALTER TABLE import_entry ADD COLUMN sequence_ref TEXT NOT NULL DEFAULT '';
CREATE TABLE data_run (
 id TEXT NOT NULL, firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, dataset_id TEXT NOT NULL,
 kind TEXT NOT NULL CHECK(kind IN ('balance','bank','analytics')),
 rule_version TEXT NOT NULL, population_sha TEXT NOT NULL, parameters TEXT NOT NULL,
 source_name TEXT, source_sha TEXT, source BLOB, result_json TEXT NOT NULL, result_sha TEXT NOT NULL,
 created_by TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,mission_id,dataset_id,id),
 FOREIGN KEY(firm_id,mission_id,dataset_id) REFERENCES import_dataset(firm_id,mission_id,id),
 FOREIGN KEY(firm_id,created_by) REFERENCES actor(firm_id,id),
 CHECK((source_name IS NULL AND source_sha IS NULL AND source IS NULL) OR
 (source_name IS NOT NULL AND source_sha IS NOT NULL AND length(source_sha)=64 AND length(source)>0 AND length(source)<=16777216))
);
CREATE INDEX data_run_dataset ON data_run(firm_id,mission_id,dataset_id,kind,created_at);
CREATE TABLE bank_match (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL,dataset_id TEXT NOT NULL,run_id TEXT NOT NULL,id TEXT NOT NULL,
 gl_rows_json TEXT NOT NULL,bank_rows_json TEXT NOT NULL,amount_minor TEXT NOT NULL,rationale TEXT NOT NULL,
 created_by TEXT NOT NULL,created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,mission_id,dataset_id,run_id,id),
 FOREIGN KEY(firm_id,mission_id,dataset_id,run_id) REFERENCES data_run(firm_id,mission_id,dataset_id,id),
 FOREIGN KEY(firm_id,created_by) REFERENCES actor(firm_id,id)
);
CREATE TABLE bank_allocation (
 firm_id TEXT NOT NULL,mission_id TEXT NOT NULL,dataset_id TEXT NOT NULL,run_id TEXT NOT NULL,
 match_id TEXT NOT NULL,side TEXT NOT NULL CHECK(side IN ('gl','bank')),source_row INTEGER NOT NULL,
 PRIMARY KEY(firm_id,mission_id,dataset_id,run_id,side,source_row),
 FOREIGN KEY(firm_id,mission_id,dataset_id,run_id,match_id) REFERENCES bank_match(firm_id,mission_id,dataset_id,run_id,id)
);
CREATE TABLE analysis_note (
 firm_id TEXT NOT NULL,mission_id TEXT NOT NULL,dataset_id TEXT NOT NULL,run_id TEXT NOT NULL,id TEXT NOT NULL,
 subject TEXT NOT NULL,decision TEXT NOT NULL CHECK(decision IN ('investigate','explained')),rationale TEXT NOT NULL,
 created_by TEXT NOT NULL,created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,mission_id,dataset_id,run_id,id),
 FOREIGN KEY(firm_id,mission_id,dataset_id,run_id) REFERENCES data_run(firm_id,mission_id,dataset_id,id),
 FOREIGN KEY(firm_id,created_by) REFERENCES actor(firm_id,id)
);
CREATE TRIGGER data_run_no_update BEFORE UPDATE ON data_run BEGIN SELECT RAISE(ABORT,'RUN_IMMUTABLE'); END;
CREATE TRIGGER data_run_no_delete BEFORE DELETE ON data_run BEGIN SELECT RAISE(ABORT,'RUN_IMMUTABLE'); END;
CREATE TRIGGER bank_match_no_update BEFORE UPDATE ON bank_match BEGIN SELECT RAISE(ABORT,'MATCH_IMMUTABLE'); END;
CREATE TRIGGER bank_match_no_delete BEFORE DELETE ON bank_match BEGIN SELECT RAISE(ABORT,'MATCH_IMMUTABLE'); END;
CREATE TRIGGER bank_allocation_no_update BEFORE UPDATE ON bank_allocation BEGIN SELECT RAISE(ABORT,'MATCH_IMMUTABLE'); END;
CREATE TRIGGER bank_allocation_no_delete BEFORE DELETE ON bank_allocation BEGIN SELECT RAISE(ABORT,'MATCH_IMMUTABLE'); END;
CREATE TRIGGER analysis_note_no_update BEFORE UPDATE ON analysis_note BEGIN SELECT RAISE(ABORT,'NOTE_IMMUTABLE'); END;
CREATE TRIGGER analysis_note_no_delete BEFORE DELETE ON analysis_note BEGIN SELECT RAISE(ABORT,'NOTE_IMMUTABLE'); END;
