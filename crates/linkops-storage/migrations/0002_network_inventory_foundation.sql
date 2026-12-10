CREATE TABLE sites (
  id TEXT PRIMARY KEY CHECK (length(id) = 36),
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE RESTRICT,
  name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 128),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  UNIQUE (workspace_id, name), UNIQUE (workspace_id, id)
);
CREATE TABLE network_profiles (
  id TEXT PRIMARY KEY CHECK (length(id) = 36),
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE RESTRICT,
  name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 128),
  revision INTEGER NOT NULL DEFAULT 1 CHECK (revision >= 1),
  scope_cidr TEXT CHECK (length(scope_cidr) <= 64),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  UNIQUE (workspace_id, name, revision), UNIQUE (workspace_id, id)
);
CREATE TABLE devices (
  id TEXT PRIMARY KEY CHECK (length(id) = 36),
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE RESTRICT,
  site_id TEXT,
  display_name TEXT NOT NULL CHECK (length(display_name) BETWEEN 1 AND 128),
  manufacturer TEXT CHECK (length(manufacturer) <= 128),
  model TEXT CHECK (length(model) <= 128),
  state TEXT NOT NULL DEFAULT 'inventory' CHECK (state IN ('inventory','retired')),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  FOREIGN KEY (workspace_id, site_id) REFERENCES sites(workspace_id, id) ON DELETE RESTRICT,
  UNIQUE (workspace_id, id)
);
CREATE INDEX devices_workspace_idx ON devices(workspace_id, site_id);
CREATE TABLE device_interfaces (
  id TEXT PRIMARY KEY CHECK (length(id) = 36),
  workspace_id TEXT NOT NULL,
  device_id TEXT NOT NULL,
  stable_name TEXT NOT NULL CHECK (length(stable_name) BETWEEN 1 AND 128),
  FOREIGN KEY (workspace_id, device_id) REFERENCES devices(workspace_id, id) ON DELETE RESTRICT,
  UNIQUE (device_id, stable_name), UNIQUE (workspace_id, device_id, id)
);
CREATE TABLE device_addresses (
  id TEXT PRIMARY KEY CHECK (length(id) = 36),
  workspace_id TEXT NOT NULL,
  device_id TEXT NOT NULL,
  interface_id TEXT,
  address TEXT NOT NULL CHECK (length(address) BETWEEN 3 AND 45),
  scope_id TEXT NOT NULL CHECK (length(scope_id) = 36),
  valid_from TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  valid_to TEXT,
  FOREIGN KEY (workspace_id, device_id) REFERENCES devices(workspace_id, id) ON DELETE RESTRICT,
  FOREIGN KEY (workspace_id, device_id, interface_id) REFERENCES device_interfaces(workspace_id, device_id, id) ON DELETE RESTRICT,
  FOREIGN KEY (workspace_id, scope_id) REFERENCES network_profiles(workspace_id, id) ON DELETE RESTRICT,
  CHECK (valid_to IS NULL OR valid_to >= valid_from)
);
CREATE INDEX addresses_scope_idx ON device_addresses(workspace_id, scope_id, address, valid_to);
