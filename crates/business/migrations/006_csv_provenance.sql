-- Historical source_row remains immutable; NULL means unavailable (legacy or XLSX).
ALTER TABLE import_entry ADD COLUMN source_record INTEGER CHECK(source_record IS NULL OR source_record>0);
