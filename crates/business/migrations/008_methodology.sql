CREATE TABLE m4_catalogue (
 firm_id TEXT NOT NULL, pack_id TEXT NOT NULL, pack_version TEXT NOT NULL, sha256 TEXT NOT NULL CHECK(length(sha256)=64),
 content BLOB NOT NULL CHECK(length(content) BETWEEN 1 AND 2000000),
 PRIMARY KEY(firm_id,pack_id,pack_version), UNIQUE(firm_id,pack_id,pack_version,sha256),
 FOREIGN KEY(firm_id) REFERENCES firm(id)
);
CREATE TABLE m4_binding (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, pack_id TEXT NOT NULL, pack_version TEXT NOT NULL,
 sha256 TEXT NOT NULL, rationale TEXT NOT NULL, created_by TEXT NOT NULL,
 created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,mission_id),
 FOREIGN KEY(firm_id,mission_id) REFERENCES mission(firm_id,id),
 FOREIGN KEY(firm_id,mission_id,created_by) REFERENCES mission_member(firm_id,mission_id,actor_id),
 FOREIGN KEY(firm_id,pack_id,pack_version,sha256) REFERENCES m4_catalogue(firm_id,pack_id,pack_version,sha256)
);
-- An append-only ordered event stream; revision is an optimistic lock on the mission.
CREATE TABLE m4_record (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, revision INTEGER NOT NULL CHECK(revision BETWEEN 1 AND 20000),
 kind TEXT NOT NULL CHECK(kind IN ('scope','risk','control','question','procedure')),
 entity_id TEXT NOT NULL, content_json TEXT NOT NULL CHECK(length(content_json) BETWEEN 1 AND 50000),
 created_by TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,mission_id,revision),
 FOREIGN KEY(firm_id,mission_id) REFERENCES m4_binding(firm_id,mission_id),
 FOREIGN KEY(firm_id,mission_id,created_by) REFERENCES mission_member(firm_id,mission_id,actor_id)
);
CREATE INDEX m4_record_entity ON m4_record(firm_id,mission_id,kind,entity_id,revision DESC);
CREATE TABLE m4_compare (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, id TEXT NOT NULL,
 dataset_id TEXT NOT NULL, prior_mission_id TEXT NOT NULL, prior_dataset_id TEXT NOT NULL,
 metadata_json TEXT NOT NULL, created_by TEXT NOT NULL,
 created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,mission_id,id),
 FOREIGN KEY(firm_id,mission_id,dataset_id) REFERENCES import_dataset(firm_id,mission_id,id),
 FOREIGN KEY(firm_id,prior_mission_id,prior_dataset_id) REFERENCES import_dataset(firm_id,mission_id,id),
 FOREIGN KEY(firm_id,mission_id,created_by) REFERENCES mission_member(firm_id,mission_id,actor_id)
);
CREATE TABLE m4_compare_row (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, compare_id TEXT NOT NULL, account TEXT NOT NULL,
 content_json TEXT NOT NULL,
 PRIMARY KEY(firm_id,mission_id,compare_id,account),
 FOREIGN KEY(firm_id,mission_id,compare_id) REFERENCES m4_compare(firm_id,mission_id,id)
);
CREATE TRIGGER m4_catalogue_no_update BEFORE UPDATE ON m4_catalogue BEGIN SELECT RAISE(ABORT,'M4_IMMUTABLE'); END;
CREATE TRIGGER m4_catalogue_no_delete BEFORE DELETE ON m4_catalogue BEGIN SELECT RAISE(ABORT,'M4_IMMUTABLE'); END;
CREATE TRIGGER m4_binding_no_update BEFORE UPDATE ON m4_binding BEGIN SELECT RAISE(ABORT,'M4_IMMUTABLE'); END;
CREATE TRIGGER m4_binding_no_delete BEFORE DELETE ON m4_binding BEGIN SELECT RAISE(ABORT,'M4_IMMUTABLE'); END;
CREATE TRIGGER m4_record_no_update BEFORE UPDATE ON m4_record BEGIN SELECT RAISE(ABORT,'M4_IMMUTABLE'); END;
CREATE TRIGGER m4_record_no_delete BEFORE DELETE ON m4_record BEGIN SELECT RAISE(ABORT,'M4_IMMUTABLE'); END;
CREATE TRIGGER m4_compare_no_update BEFORE UPDATE ON m4_compare BEGIN SELECT RAISE(ABORT,'M4_IMMUTABLE'); END;
CREATE TRIGGER m4_compare_no_delete BEFORE DELETE ON m4_compare BEGIN SELECT RAISE(ABORT,'M4_IMMUTABLE'); END;
CREATE TRIGGER m4_compare_row_no_update BEFORE UPDATE ON m4_compare_row BEGIN SELECT RAISE(ABORT,'M4_IMMUTABLE'); END;
CREATE TRIGGER m4_compare_row_no_delete BEFORE DELETE ON m4_compare_row BEGIN SELECT RAISE(ABORT,'M4_IMMUTABLE'); END;
