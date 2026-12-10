# Requirements traceability

Stable IDs map to design and future acceptance evidence. Classification follows the [PRD](PRD.md). Tests are planned unless marked P01 documentation review.

| ID | Class | Requirement | Design | Phase / acceptance evidence |
| --- | --- | --- | --- | --- |
| LO-001 | MUST | Offline local core, no account/server/telemetry | PROJECT_CONTEXT, ADR-0001 | P08 offline smoke and packet egress test |
| LO-002 | MUST | SQLite with migration/foreign keys | DATABASE, ADR-0004 | P01-03 migration/restore test |
| LO-003 | MUST | Explicit authorized discovery scopes | NETWORK_DISCOVERY | P02 scope rejection/rate test |
| LO-004 | MUST | Exact UUID/model/revision/firmware identity | DEVICE_COMPATIBILITY | P02 registry identity tests |
| LO-005 | MUST | Typed unsupported adapter results | DEVICE_ADAPTERS, ADR-0005 | P03 adapter matrix |
| LO-006 | MUST | Host verification and protected secrets | SECURITY_ARCHITECTURE, ADR-0006 | P01-03 and P08 security tests |
| LO-007 | MUST | Evidence/confidence topology | TOPOLOGY, ADR-0008 | P04 stale/inferred tests |
| LO-008 | MUST | Metric quality and bounded retention | MONITORING, ADR-0012 | P04/P08 gap/load tests |
| LO-009 | MUST | Authorized safe writes and recovery | PROVISIONING, ADR-0009 | P06 hardware fault tests |
| LO-010 | MUST | Secure service IPC and one writer | ARCHITECTURE, ADR-0007 | P04 cross-user/lifecycle test |
| LO-011 | MUST | Scoped IP uniqueness | DATABASE | P05 overlap/conflict test |
| LO-012 | MUST | Hardware certification evidence | DEVICE_COMPATIBILITY, ADR-0011 | P03/P07 physical matrix |
| LO-013 | SHOULD | Arabic/English and RTL/LTR | DESIGN_SYSTEM | P01-04 UI/keyboard tests |
| LO-014 | SHOULD | Standard 500-device target | PERFORMANCE_TARGETS | P08 measured load report |
| LO-015 | COULD | Offline geographic view | TOPOLOGY | future offline tile test |
| LO-016 | FUTURE | Optional AXENIS linking without implicit sync | INTEGRATION, ADR-0010 | P09 unlink/privacy tests |
| LO-017 | OUT OF SCOPE | Billing/CRM/vouchers/accounting | PROJECT_CONTEXT | P01 architecture review |

New requirements receive immutable IDs; retired IDs remain recorded. P01-01 review checks that every MUST has a design and a future evidence path, not that implementation tests have run.

## P01-03 local storage evidence

| ID | Status in P01-03 | Evidence and remaining boundary |
| --- | --- | --- |
| LO-001 | Implemented locally; offline-host qualification pending | File-backed SQLite, DPAPI and no account/cloud API; complete disconnected-host test remains P08 |
| LO-002 | Implemented; migration upgrade fault matrix partial | Three SQLx migrations, FK/WAL/PRAGMA validation, repeat init, corruption/newer-schema and protected snapshot tests |
| LO-004 | Partial | Random UUID for inventory device; exact model/firmware identity and physical verification remain P02/P03 |
| LO-006 | Partial | Current-user DPAPI, context binding and owner ACL; SSH host verification and cross-user proof remain future work |
| LO-010 | Partial | Single native process lock and one-connection pool; service IPC is not implemented |
| LO-016 | Deferred | No account, mapping, sync or remote identity; local UUIDs remain independent |
| LO-022 | Implemented foundation | Read-only sanitized storage state and separate native-core readiness |
| LO-023 | Partial | Database-only DPAPI-protected snapshot and isolated restore; portable credential recovery deferred |

P01-03 inventory entities are storage primitives. They do not constitute discovery, management, monitoring, IPAM allocation or hardware compatibility evidence.

## P01-02 foundation requirements

| ID | Class | Requirement | Implementation | Evidence |
| --- | --- | --- | --- | --- |
| LO-018 | MUST | Native read-only status from Rust, distinct from product readiness | linkops-domain/core and Tauri command | 6/6 Rust tests; native release window displayed actual status via IPC |
| LO-019 | MUST | Browser preview never pretends to be native | typed frontend boundary | Vitest fallback test passed |
| LO-020 | MUST | Restricted Tauri command and CSP surface | build manifest, main capability, CSP | config review; native launch/IPC passed; full security audit deferred |
| LO-021 | MUST | Reproducible foundation build | pnpm/Cargo workspaces and lockfiles | frozen pnpm install, locked Cargo check/tests, native release no-bundle build passed on Windows 11 |
