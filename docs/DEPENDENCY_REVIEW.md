# Dependency and licensing review

P01-03 adds SQLx 0.9.1 (MIT OR Apache-2.0, Rust 1.94+), Tokio 1.x, UUID 1.x, thiserror 2, zeroize 1.x and windows-sys 0.61.2 for native DPAPI/ACL. `tempfile` is test-only. SQLx uses bundled SQLite; no cloud database, account or network client is introduced. Workspace MSRV is 1.94 and local pinned Rust remains 1.100.1. Dependency versions are captured by Cargo.lock. The owner must select the repository license; upstream licenses do not license this product. The exact npm and Cargo graphs are in pnpm-lock.yaml and Cargo.lock.

| Selected package | Version | Reason / constraint | License |
| --- | --- | --- | --- |
| Tauri CLI + JS API + Rust tauri | 2.13.0 | same Tauri family; Windows/WebView2; Rust crate requires 1.92+ | Apache-2.0 OR MIT |
| tauri-build | 2.8.0 | current stable build helper compatible with Tauri 2 | Apache-2.0 OR MIT |
| React + React DOM | 19.3.1 | matching runtime pair | MIT |
| TypeScript | 5.9.3 | typescript-eslint 8.74 requires <6.1; rejected TS 7.0.2 | Apache-2.0 |
| Vite + plugin-react | 8.4.1 + 6.3.1 | plugin peer requires Vite 8 | MIT |
| Vitest | 5.1.2 | @testing-library/jest-dom 8 requires Vitest 5 | MIT |
| ESLint + typescript-eslint | 10.16.0 + 8.74.0 | compatible peer range includes ESLint 10 and TS 5.9 | MIT |
| Prettier | 3.10.2 | formatting only | MIT |
| Node.js + pnpm | 24.19.0 + 11.19.0 locally | jsdom 31 requires Node 24.15+; pnpm version pinned in root package | Node MIT; pnpm MIT |

P01-02 verified its original dependencies on 2026-12-06 via npm and crates.io metadata and local installation. Rust 1.100.1 for x86_64-pc-windows-msvc remains pinned. The original foundation used MSRV 1.92 and 405 locked packages; P01-03 raised MSRV to 1.94 for SQLx and updated Cargo.lock. `pnpm audit --audit-level high` found no known vulnerabilities at P01-02 review time; this is not a release security audit. Current build and test evidence is recorded in IMPLEMENTATION_STATUS.

| Candidate | Role and decision | Review / alternative |
| --- | --- | --- |
| Tauri v2 and Rust | implemented desktop/native foundation; Tokio deferred as a direct dependency | Windows requires C++ Build Tools, WebView2 and MSVC Rust; compare Electron size/process model if later qualification fails |
| React, TypeScript, Vite, pnpm | proposed UI/toolchain | lockfile and offline install test; compare simpler UI only if requirements change |
| SQLite, SQLx | implemented local store | Bundled SQLite, migrations and WAL tested on Windows; performance/recovery qualification remains |
| Tailwind, shadcn/ui, Lucide, Zustand, i18next | proposed UI/localization | check each package/source license, accessibility and RTL; no remote assets |
| React Flow, ELK.js, ECharts | topology/layout/charts | verify commercial redistribution terms, bundle size and large-graph behavior |
| MapLibre GL JS | future optional maps | offline tiles/data licensing; no mandatory remote map |
| SSH/SNMP libraries | protocol candidates only | review algorithms, maintenance, license and physical interoperability before selection |
| Windows DPAPI | implemented current-user secret protection | Same-user and administrator limits; cross-user/service compatibility remains unverified |

Official references reviewed on 2026-12-05: [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/), [Tauri architecture/license](https://v2.tauri.app/concept/architecture/), [SQLx documentation](https://docs.rs/sqlx/latest/sqlx/). Other dependency license/maintenance checks remain **unverified**; no blanket compatibility claim is made.

P01-02 also reviewed [Tauri capabilities](https://v2.tauri.app/security/capabilities/), [CSP](https://v2.tauri.app/security/csp/), [official rustup](https://rustup.rs/) and [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/). CI action tags were resolved to commit SHAs in the Windows workflow. Transitive license inventory and Windows 10 qualification remain release work.
