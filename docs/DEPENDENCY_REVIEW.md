# Dependency and licensing review

P01-02 pins only its foundation dependencies. The owner must select the repository license; upstream licenses do not license this product. The exact npm and Cargo dependency graphs are recorded in pnpm-lock.yaml and Cargo.lock.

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

Verified 2026-12-06 via npm package metadata, crates.io metadata and local installation. Rust 1.100.1 for x86_64-pc-windows-msvc is pinned in rust-toolchain.toml with rustfmt and clippy; the workspace MSRV remains 1.92. `cargo generate-lockfile` resolved 405 packages, `cargo check --workspace --locked`, six Rust tests and Clippy passed on Windows 11. `pnpm audit --audit-level high` reported no known vulnerabilities at this time; this does not replace release security review. Native release build and launch verification are recorded separately in IMPLEMENTATION_STATUS.

| Candidate | Role and decision | Review / alternative |
| --- | --- | --- |
| Tauri v2 and Rust | implemented desktop/native foundation; Tokio deferred as a direct dependency | Windows requires C++ Build Tools, WebView2 and MSVC Rust; compare Electron size/process model if later qualification fails |
| React, TypeScript, Vite, pnpm | proposed UI/toolchain | lockfile and offline install test; compare simpler UI only if requirements change |
| SQLite, SQLx | proposed local store | SQLx SQLite links libsqlite3; test migrations and WAL on Windows; compare rusqlite for simpler sync layer |
| Tailwind, shadcn/ui, Lucide, Zustand, i18next | proposed UI/localization | check each package/source license, accessibility and RTL; no remote assets |
| React Flow, ELK.js, ECharts | topology/layout/charts | verify commercial redistribution terms, bundle size and large-graph behavior |
| MapLibre GL JS | future optional maps | offline tiles/data licensing; no mandatory remote map |
| SSH/SNMP libraries | protocol candidates only | review algorithms, maintenance, license and physical interoperability before selection |
| Windows DPAPI | proposed secret protection | service identity conflict requires proof; compare reviewed Windows Credential Manager integration |

Official references reviewed on 2026-12-05: [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/), [Tauri architecture/license](https://v2.tauri.app/concept/architecture/), [SQLx documentation](https://docs.rs/sqlx/latest/sqlx/). Other dependency license/maintenance checks remain **unverified**; no blanket compatibility claim is made.

P01-02 also reviewed [Tauri capabilities](https://v2.tauri.app/security/capabilities/), [CSP](https://v2.tauri.app/security/csp/), [official rustup](https://rustup.rs/) and [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/). CI action tags were resolved to commit SHAs in the Windows workflow. Transitive license inventory and Windows 10 qualification remain release work.
