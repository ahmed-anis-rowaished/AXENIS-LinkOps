# P01-03 database and migrations

`linkops-storage` owns one file-backed SQLx SQLite pool with one connection and an OS-held exclusive `owner.lock` file handle. A second Windows process cannot share the handle. Connections request `foreign_keys=ON`, `journal_mode=WAL`, `busy_timeout=5000` ms and `synchronous=FULL`; startup reads all four PRAGMAs and fails if they differ. WAL is never copied as a standalone backup. Graceful `Storage::close` closes the pool and releases the owner handle. Process termination releases the OS handle.

The three immutable migration files are `0001_installation_and_workspaces.sql`, `0002_network_inventory_foundation.sql` and `0003_credential_references_and_audit.sql`. SQLx records versions and checksums in `_sqlx_migrations`. SQL files use LF in Git to avoid platform-dependent checksum changes. Startup checks `integrity_check`, `user_version` and migration history before running pending migrations; versions newer than 3 fail closed. An existing version 1 or 2 database gets a protected `VACUUM INTO` snapshot before migration. Migration failure leaves the source file in place. Future schema changes must add a new migration, never edit these files after distribution.

```mermaid
erDiagram
  installations { string id PK }
  workspaces { string id PK }
  local_operators { string id PK string workspace_id FK string identity_ref }
  application_settings { string workspace_id FK string key PK string value }
  sites { string id PK string workspace_id FK }
  network_profiles { string id PK string workspace_id FK }
  devices { string id PK string workspace_id FK string site_id FK }
  device_interfaces { string id PK string device_id FK }
  device_addresses { string id PK string device_id FK string interface_id FK string scope_id FK }
  credential_references { string id PK string device_id FK string vault_id }
  audit_logs { string id PK string operator_id FK }
  workspaces ||--o{ local_operators : owns
  workspaces ||--o{ application_settings : scopes
  workspaces ||--o{ sites : owns
  workspaces ||--o{ network_profiles : owns
  workspaces ||--o{ devices : owns
  sites o|--o{ devices : contains
  devices ||--o{ device_interfaces : has
  devices ||--o{ device_addresses : has
  network_profiles ||--o{ device_addresses : scopes
  devices ||--o{ credential_references : references
  local_operators ||--o{ audit_logs : attributes
```

All entity IDs are 36-character UUID strings generated locally. Composite foreign keys enforce matching workspace, site, device, interface and network-profile ownership. Addresses use canonical `std::net::IpAddr` text and network-profile scope; they are historical rows and have no global IP uniqueness rule. Profile CIDRs are validated as IP/prefix before insertion. A device row is unverified inventory data, not evidence of a physical device. No default device, profile or discovery scope is created.

First run inserts one installation UUID, an empty `Local workspace`, a local operator linked to a DPAPI-protected Windows identity record, typed `theme=system` and `locale=en`, and one initialization audit event in a transaction. Reopening reuses these records. The operator reference is a random UUID, not a password or login. `set_theme` and credential state transitions commit audit events with state changes. Audit rows are append-only through the application and guarded by SQLite triggers; anyone with direct file write access can still tamper with the database. Full repository CRUD and richer audit policy are future work.

Runtime files are under `%LOCALAPPDATA%/com.axenis.linkops/{development|production}/`. The exact Tauri-resolved parent is verified on native launch. `data`, `vault` and `backups` are created as needed. The current user owns the protected DACL; reparse paths and UNC paths are rejected. The SQLite file and WAL/SHM are under the restricted data directory. Tests use disposable temporary directories and never the application database.
