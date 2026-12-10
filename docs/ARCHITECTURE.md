# Software architecture

## Status and boundaries

This is the architecture for the local edition. P01-02 implemented the minimal Tauri v2/React/TypeScript host and Rust status use case. P01-03 implements the local SQLite and DPAPI foundation; the broader network sections below remain proposed. The domain does not import Tauri, SQLx or vendor libraries.

```mermaid
flowchart LR
 UI[React UI] --> API[Tauri command boundary]
 API --> APP[Application use cases]
 BG[Background coordinator] --> APP
 APP --> DOM[Domain models and ports]
 DB[SQLite repository] -.->|implements| DOM
 VAULT[Credential vault] -.->|implements| DOM
 AD[Device adapters] -.->|implements| DOM
 AD --> PROTO[Network protocols]
 INT[Future optional AXENIS integration] -.->|future port| DOM
```

Presentation owns navigation, localization, feedback and visualization, never credentials or privileged commands. Application owns workflows, authorization context, jobs and transaction boundaries. Domain owns identities, interfaces, links, VLANs, allocations, capabilities, incidents and invariants. Infrastructure owns SQLx repositories, vault, transports, adapters, files and logs. Background coordination owns polling and incident scheduling. Future integration has no 1.0 implementation.

Dependency direction: UI → application → domain ports; infrastructure implements ports and is wired at composition root. Background service reuses application/domain crates. No adapter imports presentation. Avoid circular dependencies; create crates only when needed. See [component ownership](DEVELOPMENT_WORKFLOW.md).

## Trust and ownership

The initial single-user native coordinator should own database writes and credential access. A later Windows service is **proposed**, conditional on proving secure secret access across identities. If used, it becomes the only write coordinator; UI sends typed, authenticated IPC requests, not shell commands or plaintext secrets. Named-pipe ACLs bind authorized Windows identities; server verifies client identity and request authorization. No unauthenticated localhost API. Drain jobs and checkpoint database on shutdown. See [ADR-0007](adr/ADR-0007.md).

Device writes need explicit authorization, compatibility check, backup, diff, preview, staged apply, verification and recovery. Discovery and monitoring are read-only by default. Network scope is a profile policy, never implicit subnet expansion. See [discovery](NETWORK_DISCOVERY.md), [adapters](DEVICE_ADAPTERS.md) and [provisioning](PROVISIONING.md).

## Planned repository map

apps/desktop owns Tauri and UI. crates/linkops-domain contains pure models/ports; linkops-core use cases; linkops-storage SQLx; linkops-security vault/policy; linkops-protocols transports; linkops-discovery observations; linkops-adapters vendor implementations; linkops-telemetry scheduling; linkops-topology evidence graph; linkops-ipam allocations; linkops-diagnostics incident evidence; linkops-provisioning safe jobs; linkops-service future Windows service; linkops-integration future AXENIS contracts. packages owns shared UI code, adapters compatibility metadata, profiles examples, migrations SQLite changes, fixtures synthetic data, tests cross-layer tests, scripts maintenance and docs decisions. All paths are **planned only**, introduced incrementally.

P01 reviews dependency and trust boundaries; P02 tests mock transports and scope; P03 verifies adapters; P04 tests scheduler/topology/service; P06 tests recovery faults; P08 qualifies Windows offline installer, performance and security.

## Implemented P01-02 slice

The development-only CSP permits local Vite HMR over ws://127.0.0.1:1420 and inline development styles. These allowances are absent from the production CSP.

The actual workspace has apps/desktop, crates/linkops-domain and crates/linkops-core. The domain validates product identity and enumerates build/local modes. Core owns ApplicationStatusService and lifecycle state. The Tauri composition root registers only `get_runtime_status`, maps typed core results to an allowlisted JSON response and converts failures to safe code/message pairs. The frontend's dedicated native module checks for Tauri, validates response shape and distinguishes browser preview from command failure. UI tests use mocked IPC and do not count as native IPC proof.

The production CSP permits bundled self resources and Tauri IPC only; the single main-window capability grants two read-only status commands. `tauri_build::AppManifest` restricts those commands to generated permissions. No shell, filesystem, HTTP, SQL, updater or account plugin is installed. The internal identifier `com.axenis.linkops` remains proposed for owner approval before distribution.

## P01-03 implemented storage boundary

`linkops-storage` owns the SQLx SQLite pool, migrations, single-process lock, scoped storage operations and protected database snapshots. `linkops-security` owns Windows ACL validation, current-user DPAPI, operator identity protection and native credential vault files. The Tauri composition root initializes them asynchronously and exposes only sanitized readiness through `get_local_storage_status`. React never receives raw storage or vault interfaces. The current writer coordinator is the interactive native process; a future service identity and authenticated IPC remain unresolved. See [migrations](DATABASE_MIGRATIONS.md), [vault](CREDENTIAL_VAULT.md) and [recovery](LOCAL_DATA_RECOVERY.md).
