CREATE TABLE credential_references (
  id TEXT PRIMARY KEY CHECK (length(id) = 36),
  workspace_id TEXT NOT NULL,
  device_id TEXT NOT NULL,
  purpose TEXT NOT NULL CHECK (purpose IN ('ssh','snmp','api')),
  vault_id TEXT NOT NULL UNIQUE CHECK (length(vault_id) = 36),
  state TEXT NOT NULL CHECK (state IN ('pending','ready','unavailable','revoked')),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  rotated_at TEXT,
  FOREIGN KEY (workspace_id, device_id) REFERENCES devices(workspace_id, id) ON DELETE RESTRICT,
  UNIQUE (device_id, purpose)
);
CREATE TABLE audit_logs (
  id TEXT PRIMARY KEY CHECK (length(id) = 36),
  workspace_id TEXT NOT NULL,
  operator_id TEXT NOT NULL,
  action TEXT NOT NULL CHECK (action IN ('application_initialized','workspace_created','settings_updated','credential_created','credential_rotated','credential_revoked','credential_unavailable','backup_completed')),
  outcome TEXT NOT NULL CHECK (outcome IN ('succeeded','failed')),
  target_type TEXT NOT NULL CHECK (length(target_type) BETWEEN 1 AND 40),
  target_id TEXT NOT NULL CHECK (length(target_id) <= 36),
  correlation_id TEXT NOT NULL CHECK (length(correlation_id) = 36),
  at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  FOREIGN KEY (workspace_id, operator_id) REFERENCES local_operators(workspace_id, id) ON DELETE RESTRICT
);
CREATE INDEX audit_workspace_at_idx ON audit_logs(workspace_id, at);
CREATE TRIGGER audit_no_update BEFORE UPDATE ON audit_logs BEGIN SELECT RAISE(ABORT, 'audit append only'); END;
CREATE TRIGGER audit_no_delete BEFORE DELETE ON audit_logs BEGIN SELECT RAISE(ABORT, 'audit append only'); END;
PRAGMA user_version = 3;
