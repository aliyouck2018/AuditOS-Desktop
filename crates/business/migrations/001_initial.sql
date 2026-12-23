-- M2, schema v1. All writes through the local Rust service.
CREATE TABLE firm (
 id TEXT PRIMARY KEY, legal_name TEXT NOT NULL, country TEXT NOT NULL,
 currency TEXT NOT NULL, profile_actor TEXT NOT NULL
);
CREATE TABLE actor (
 id TEXT NOT NULL, firm_id TEXT NOT NULL REFERENCES firm(id),
 display_name TEXT NOT NULL, role TEXT NOT NULL CHECK(role IN ('local_admin','associate','manager','auditor','read_only')),
 active INTEGER NOT NULL CHECK(active IN (0,1)), PRIMARY KEY(firm_id,id)
);
CREATE UNIQUE INDEX only_local_admin ON actor(firm_id) WHERE role='local_admin';
CREATE TABLE client (
 id TEXT NOT NULL, firm_id TEXT NOT NULL REFERENCES firm(id),
 client_code TEXT NOT NULL COLLATE NOCASE, legal_name TEXT NOT NULL, identifier TEXT NOT NULL,
 jurisdiction TEXT NOT NULL, sector TEXT NOT NULL,
 created_by TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,id), UNIQUE(firm_id,client_code),
 FOREIGN KEY(firm_id,created_by) REFERENCES actor(firm_id,id)
);
CREATE TABLE permanent_file (
 id TEXT NOT NULL, firm_id TEXT NOT NULL, client_id TEXT NOT NULL, version INTEGER NOT NULL CHECK(version>0),
 notes TEXT NOT NULL, created_by TEXT NOT NULL,
 created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,id), UNIQUE(firm_id,client_id,version),
 FOREIGN KEY(firm_id,client_id) REFERENCES client(firm_id,id),
 FOREIGN KEY(firm_id,created_by) REFERENCES actor(firm_id,id)
);
CREATE TABLE mission (
 id TEXT NOT NULL, firm_id TEXT NOT NULL, client_id TEXT NOT NULL,
 mission_ref TEXT NOT NULL COLLATE NOCASE, mission_type TEXT NOT NULL CHECK(mission_type IN ('cac','contractual')),
 mandate TEXT NOT NULL COLLATE NOCASE, period_start TEXT NOT NULL, period_end TEXT NOT NULL CHECK(period_end>=period_start),
 currency TEXT NOT NULL, pack TEXT NOT NULL CHECK(pack IN ('syscohada','banking','insurance')),
 pack_version TEXT NOT NULL, methodology_version TEXT NOT NULL,
 state TEXT NOT NULL CHECK(state IN ('draft','active','declined')),
 due_date TEXT NOT NULL CHECK(due_date>=period_end), lead_actor_id TEXT NOT NULL,
 created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,id), UNIQUE(firm_id,mission_ref),
 UNIQUE(firm_id,client_id,mission_type,mandate,period_start,period_end),
 FOREIGN KEY(firm_id,client_id) REFERENCES client(firm_id,id),
 FOREIGN KEY(firm_id,lead_actor_id) REFERENCES actor(firm_id,id)
);
CREATE TABLE mission_member (
 firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, actor_id TEXT NOT NULL,
 PRIMARY KEY(firm_id,mission_id,actor_id),
 FOREIGN KEY(firm_id,mission_id) REFERENCES mission(firm_id,id),
 FOREIGN KEY(firm_id,actor_id) REFERENCES actor(firm_id,id)
);
CREATE TABLE acceptance_decision (
 id TEXT NOT NULL, firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, version INTEGER NOT NULL,
 independence TEXT NOT NULL CHECK(independence IN ('clear','issue')),
 conflict TEXT NOT NULL CHECK(conflict IN ('clear','issue')),
 decision TEXT NOT NULL CHECK(decision IN ('accept','decline')), rationale TEXT NOT NULL,
 reviewer_actor_id TEXT NOT NULL,
 decided_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 PRIMARY KEY(firm_id,id), UNIQUE(firm_id,mission_id,version),
 FOREIGN KEY(firm_id,mission_id) REFERENCES mission(firm_id,id),
 FOREIGN KEY(firm_id,reviewer_actor_id) REFERENCES actor(firm_id,id)
);
CREATE TABLE planning_task (
 id TEXT NOT NULL, firm_id TEXT NOT NULL, mission_id TEXT NOT NULL, title TEXT NOT NULL, due_date TEXT NOT NULL,
 assignee_id TEXT NOT NULL, estimated_minutes INTEGER NOT NULL CHECK(estimated_minutes>=0),
 status TEXT NOT NULL CHECK(status IN ('todo','done')),
 PRIMARY KEY(firm_id,id),
 FOREIGN KEY(firm_id,mission_id) REFERENCES mission(firm_id,id),
 FOREIGN KEY(firm_id,mission_id,assignee_id) REFERENCES mission_member(firm_id,mission_id,actor_id)
);
CREATE TABLE audit_event (
 seq INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT NOT NULL UNIQUE, firm_id TEXT NOT NULL,
 actor_id TEXT NOT NULL, mission_id TEXT, action TEXT NOT NULL, target_id TEXT NOT NULL,
 occurred_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
 FOREIGN KEY(firm_id,actor_id) REFERENCES actor(firm_id,id),
 FOREIGN KEY(firm_id,mission_id) REFERENCES mission(firm_id,id)
);
CREATE TRIGGER event_no_update BEFORE UPDATE ON audit_event BEGIN SELECT RAISE(ABORT,'AUDIT_EVENT_IMMUTABLE'); END;
CREATE TRIGGER event_no_delete BEFORE DELETE ON audit_event BEGIN SELECT RAISE(ABORT,'AUDIT_EVENT_IMMUTABLE'); END;
CREATE INDEX mission_by_client ON mission(firm_id,client_id,period_end);
CREATE INDEX task_by_mission ON planning_task(firm_id,mission_id,due_date);
