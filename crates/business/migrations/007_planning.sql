-- M4.1. Append-only records, mission-scoped; evidence is validated in the service.
CREATE TABLE entity_assessment (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, version INTEGER NOT NULL CHECK(version BETWEEN 1 AND 1000),
 content_json TEXT NOT NULL CHECK(length(content_json)<=100000),
 state TEXT NOT NULL CHECK(state IN ('draft','documented')),
 created_by TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,mission_id,version),
 FOREIGN KEY(firm_id,mission_id) REFERENCES mission(firm_id,id),
 FOREIGN KEY(firm_id,mission_id,created_by) REFERENCES mission_member(firm_id,mission_id,actor_id)
);
CREATE TABLE materiality_version (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, version INTEGER NOT NULL CHECK(version BETWEEN 1 AND 1000),
 assessment_version INTEGER NOT NULL, content_json TEXT NOT NULL CHECK(length(content_json)<=100000),
 created_by TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,mission_id,version),
 FOREIGN KEY(firm_id,mission_id,assessment_version) REFERENCES entity_assessment(firm_id,mission_id,version),
 FOREIGN KEY(firm_id,mission_id,created_by) REFERENCES mission_member(firm_id,mission_id,actor_id)
);
CREATE TRIGGER entity_assessment_no_update BEFORE UPDATE ON entity_assessment BEGIN SELECT RAISE(ABORT,'ASSESSMENT_IMMUTABLE'); END;
CREATE TRIGGER entity_assessment_no_delete BEFORE DELETE ON entity_assessment BEGIN SELECT RAISE(ABORT,'ASSESSMENT_IMMUTABLE'); END;
CREATE TRIGGER materiality_no_update BEFORE UPDATE ON materiality_version BEGIN SELECT RAISE(ABORT,'MATERIALITY_IMMUTABLE'); END;
CREATE TRIGGER materiality_no_delete BEFORE DELETE ON materiality_version BEGIN SELECT RAISE(ABORT,'MATERIALITY_IMMUTABLE'); END;
