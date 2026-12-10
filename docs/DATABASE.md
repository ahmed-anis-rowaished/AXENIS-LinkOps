# Local data architecture

P01-03 implements the eleven foundation tables and SQLx migrations described in [database migrations](DATABASE_MIGRATIONS.md). The larger table below remains a future design candidate, not a list of implemented tables. SQLx uses one file-backed writer connection with verified foreign keys, WAL, five-second busy timeout and FULL synchronous mode. Database-only snapshots use `VACUUM INTO`, then current-user DPAPI protection; see [recovery](LOCAL_DATA_RECOVERY.md).

SQLite via SQLx is proposed. Enable foreign keys per connection, WAL where supported, a busy timeout, short transactions and a single authoritative write coordinator. Use UTC timestamps and stable UUIDs for local entities. Do not use IP as a device key. Versioned forward migrations run after a protected backup; reject unsupported newer schemas. Test interrupted migration recovery. No migration files exist in P01-01.

## Candidate relational model

Every row has created/updated UTC timestamps where meaningful. Sensitive means local restricted data; secrets themselves stay in the OS vault, not SQLite. The following table is a **design candidate**. IDs are UUIDs unless stated. Retention values are proposals to validate in P08.

| Entity | Key, important fields and relationships | Constraints and indexes | Lifecycle, retention, classification |
| --- | --- | --- | --- |
| workspaces | id, name, schema_version | unique local name; index updated_at | owned locally; until deletion; sensitive |
| installations | id, created_at, local_machine_binding | unique installation marker; no external tracking | local lifetime; restricted |
| local_operators | id, workspace_id FK, Windows SID reference, display_name | unique (workspace_id,SID); index active state | local attribution, no login; audit lifetime; restricted |
| sites | id, workspace_id FK, name, location | unique (workspace_id,name) | until deletion; sensitive |
| network_profiles | id, workspace_id FK, version, scope_policy | unique (workspace_id,name,version) | versioned; until deletion; sensitive |
| manufacturers | id, normalized_name | unique normalized_name | catalog; permanent; public |
| device_families | id, manufacturer_id FK, name | unique (manufacturer_id,name) | catalog; permanent; public |
| device_models | id, family_id FK, model_code | unique (family_id,model_code) | catalog; permanent; public |
| device_firmware | id, model_id FK, version, evidence | unique (model_id,version) | catalog; permanent; public |
| device_capabilities | id, model_id FK, firmware_range, capability, evidence | index (model_id,capability); no duplicate range record | catalog; versioned; public |
| devices | id, workspace_id FK, site_id FK nullable, model_id FK nullable, revision, serial, role, state | index (workspace_id,site_id); partial serial uniqueness only when reliable | active/retired; retain audit references; sensitive |
| device_interfaces | id, device_id FK, stable_name, mac, type | unique (device_id,stable_name); index mac | follow device; sensitive |
| device_addresses | id, device_id FK, interface_id FK nullable, address, scope_id FK, valid_from/to | index (scope_id,address,valid_to); allow history | temporal; sensitive |
| credential_references | id, device_id FK, vault_key, purpose | unique (device_id,purpose); never store secret | revocable; sensitive |
| network_links | id, workspace_id FK, endpoint device/interface FKs, type, confidence, override | index each endpoint and last_seen | temporal; sensitive |
| topology_observations | id, link_id FK nullable, source, evidence_hash, observed_at | index (link_id,observed_at) | bounded history; sensitive |
| discovery_sessions | id, profile_id FK, scope, operator, status | index (profile_id,started_at) | audit bounded; sensitive |
| vlans | id, profile_id FK, vlan_id, name | unique (profile_id,vlan_id) | profile-bound; sensitive |
| subnets | id, profile_id FK, routing_scope, cidr, purpose | unique (profile_id,routing_scope,cidr) | versioned; sensitive |
| ip_allocations | id, subnet_id FK, address, device_id FK nullable, state | unique active (subnet_id,address); index device_id | temporal; sensitive |
| ip_observations | id, subnet_id FK, address, mac, source, observed_at | index (subnet_id,address,observed_at) | bounded history; sensitive |
| metric_definitions | id, key, unit, type | unique key | catalog; permanent; public |
| telemetry_samples | id, device_id FK, metric_id FK, interface_id FK nullable, value, quality, sampled_at | index (device_id,metric_id,sampled_at) | 7 days raw proposed; sensitive |
| telemetry_aggregates | id, device_id FK, metric_id FK, bucket, min/max/avg/count | unique (device_id,metric_id,bucket) | 90 days hourly proposed; sensitive |
| monitoring_profiles | id, profile_id FK, intervals, limits | unique (profile_id,name) | versioned; sensitive |
| incidents | id, workspace_id FK, severity, state, cause_confidence | index (workspace_id,state,opened_at) | until operator archive; sensitive |
| incident_events | id, incident_id FK, type, evidence_ref, occurred_at | index (incident_id,occurred_at) | audit lifetime; sensitive |
| configuration_templates | id, workspace_id FK, version, model_constraint, content_hash | unique (workspace_id,name,version) | immutable versions; restricted |
| configuration_backups | id, device_id FK, encrypted_blob_ref, hash, captured_at | index (device_id,captured_at) | user retention policy; highly sensitive |
| configuration_snapshots | id, device_id FK, redacted_view_ref, hash | index (device_id,created_at) | user retention policy; restricted |
| provisioning_jobs | id, device_id FK, operator, state, approval, started_at | index (device_id,started_at) | immutable audit; restricted |
| provisioning_job_steps | id, job_id FK, ordinal, state, evidence | unique (job_id,ordinal) | job lifetime; restricted |
| audit_logs | id, workspace_id FK, actor, action, result, at, correlation_id | index (workspace_id,at) | retention owner policy; restricted |
| application_settings | workspace_id FK + key composite PK, typed_value | unique (workspace_id,key) | current state; sensitive |
| external_identity_mappings | id, workspace_id FK, provider, external_id | unique (provider,external_id); **P09 only** | absent in 1.0; restricted |

Prefer deleting or collapsing catalog tables if concrete adapter data does not justify them. Evidence and retention rules must avoid unlimited raw growth. See [monitoring](MONITORING.md) and [ADR-0012](adr/ADR-0012.md).

## Invariants

Address uniqueness is per routing scope and active interval, not global. Configuration jobs and audit logs are append-only at the application boundary. Foreign keys block deletion of referenced devices; retirement is preferred. Backups are encrypted before storage and integrity checked before restore. SQLite itself is not assumed encrypted; OS ACLs and protected backup keys are required. WAL files receive the same access controls and backup handling. Run integrity checks before/after restore, checkpoint consistently and restore database plus protected blobs as one manifest. Credential references store opaque vault keys only; plaintext passwords, private keys and tokens never enter SQLite.
