-- M2.1: immutable original project letters. Both native formats commit atomically.
CREATE TABLE mission_letter (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, id TEXT NOT NULL,
 template_id TEXT NOT NULL, template_version TEXT NOT NULL, version INTEGER NOT NULL CHECK(version>0),
 decision_version INTEGER NOT NULL, content_json TEXT NOT NULL,
 pdf BLOB NOT NULL, pdf_sha256 TEXT NOT NULL, docx BLOB NOT NULL, docx_sha256 TEXT NOT NULL,
 created_by TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,mission_id,id), UNIQUE(firm_id,mission_id,template_id,version),
 FOREIGN KEY(firm_id,mission_id,decision_version) REFERENCES acceptance_decision(firm_id,mission_id,version),
 FOREIGN KEY(firm_id,mission_id,created_by) REFERENCES mission_member(firm_id,mission_id,actor_id)
);
CREATE TRIGGER mission_letter_no_update BEFORE UPDATE ON mission_letter BEGIN SELECT RAISE(ABORT,'LETTER_IMMUTABLE'); END;
CREATE TRIGGER mission_letter_no_delete BEFORE DELETE ON mission_letter BEGIN SELECT RAISE(ABORT,'LETTER_IMMUTABLE'); END;
-- Synchronize the legacy mission version fields with the authoritative immutable binding.
UPDATE mission SET pack_version=(SELECT b.pack_version FROM m4_binding b WHERE b.firm_id=mission.firm_id AND b.mission_id=mission.id),
 methodology_version=(SELECT b.pack_version FROM m4_binding b WHERE b.firm_id=mission.firm_id AND b.mission_id=mission.id)
 WHERE EXISTS(SELECT 1 FROM m4_binding b WHERE b.firm_id=mission.firm_id AND b.mission_id=mission.id);
