CREATE TABLE permanent_document (
 id TEXT NOT NULL, firm_id TEXT NOT NULL, client_id TEXT NOT NULL,
 series_id TEXT NOT NULL, version INTEGER NOT NULL CHECK(version>0),
 file_name TEXT NOT NULL, mime TEXT NOT NULL CHECK(mime IN ('application/pdf','image/png','image/jpeg')),
 sha256 TEXT NOT NULL CHECK(length(sha256)=64), content BLOB NOT NULL CHECK(length(content)>0 AND length(content)<=5242880),
 created_by TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,id), UNIQUE(firm_id,client_id,series_id,version),
 FOREIGN KEY(firm_id,client_id) REFERENCES client(firm_id,id),
 FOREIGN KEY(firm_id,created_by) REFERENCES actor(firm_id,id)
);
CREATE INDEX permanent_document_client ON permanent_document(firm_id,client_id,series_id,version);
CREATE TRIGGER permanent_document_no_update BEFORE UPDATE ON permanent_document BEGIN SELECT RAISE(ABORT,'DOCUMENT_IMMUTABLE'); END;
CREATE TRIGGER permanent_document_no_delete BEFORE DELETE ON permanent_document BEGIN SELECT RAISE(ABORT,'DOCUMENT_IMMUTABLE'); END;
CREATE TRIGGER permanent_note_no_update BEFORE UPDATE ON permanent_file BEGIN SELECT RAISE(ABORT,'NOTE_IMMUTABLE'); END;
CREATE TRIGGER permanent_note_no_delete BEFORE DELETE ON permanent_file BEGIN SELECT RAISE(ABORT,'NOTE_IMMUTABLE'); END;
