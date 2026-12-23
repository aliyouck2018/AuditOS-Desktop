-- Original large CSV is represented by an ordered encrypted chunk object.
-- Legacy inline source remains unchanged; the single-byte placeholder is never exported.
ALTER TABLE import_dataset ADD COLUMN source_chunked INTEGER NOT NULL DEFAULT 0 CHECK(source_chunked IN (0,1));
CREATE TABLE import_stage (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, id TEXT NOT NULL, file_name TEXT NOT NULL,
 expected_bytes INTEGER NOT NULL CHECK(expected_bytes BETWEEN 1 AND 536870912),
 received_bytes INTEGER NOT NULL DEFAULT 0, next_chunk INTEGER NOT NULL DEFAULT 0,
 PRIMARY KEY(firm_id,mission_id,id), FOREIGN KEY(firm_id,mission_id) REFERENCES mission(firm_id,id)
);
CREATE TABLE import_stage_chunk (
 firm_id TEXT NOT NULL,mission_id TEXT NOT NULL,stage_id TEXT NOT NULL,seq INTEGER NOT NULL,bytes BLOB NOT NULL CHECK(length(bytes) BETWEEN 1 AND 524288),
 PRIMARY KEY(firm_id,mission_id,stage_id,seq),
 FOREIGN KEY(firm_id,mission_id,stage_id) REFERENCES import_stage(firm_id,mission_id,id) ON DELETE CASCADE
);
CREATE TABLE import_source_chunk (
 firm_id TEXT NOT NULL,mission_id TEXT NOT NULL,dataset_id TEXT NOT NULL,seq INTEGER NOT NULL,bytes BLOB NOT NULL CHECK(length(bytes) BETWEEN 1 AND 524288),
 PRIMARY KEY(firm_id,mission_id,dataset_id,seq),
 FOREIGN KEY(firm_id,mission_id,dataset_id) REFERENCES import_dataset(firm_id,mission_id,id)
);
CREATE TRIGGER import_source_chunk_no_update BEFORE UPDATE ON import_source_chunk BEGIN SELECT RAISE(ABORT,'SOURCE_IMMUTABLE'); END;
CREATE TRIGGER import_source_chunk_no_delete BEFORE DELETE ON import_source_chunk BEGIN SELECT RAISE(ABORT,'SOURCE_IMMUTABLE'); END;
