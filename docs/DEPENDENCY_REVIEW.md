# Dependency and licensing review

No dependency is pinned or installed by P01-01. Before P01-02, verify current versions, Windows 10/11 x64 support, maintenance, transitive licenses, security advisories, offline packaging and alternatives. The owner must select repository license; upstream licenses do not license this product.

| Candidate | Role and decision | Review / alternative |
| --- | --- | --- |
| Tauri v2, Rust, Tokio | proposed desktop/native runtime | Windows requires C++ Build Tools, WebView2 and MSVC Rust; compare Electron size/process model |
| React, TypeScript, Vite, pnpm | proposed UI/toolchain | lockfile and offline install test; compare simpler UI only if requirements change |
| SQLite, SQLx | proposed local store | SQLx SQLite links libsqlite3; test migrations and WAL on Windows; compare rusqlite for simpler sync layer |
| Tailwind, shadcn/ui, Lucide, Zustand, i18next | proposed UI/localization | check each package/source license, accessibility and RTL; no remote assets |
| React Flow, ELK.js, ECharts | topology/layout/charts | verify commercial redistribution terms, bundle size and large-graph behavior |
| MapLibre GL JS | future optional maps | offline tiles/data licensing; no mandatory remote map |
| SSH/SNMP libraries | protocol candidates only | review algorithms, maintenance, license and physical interoperability before selection |
| Windows DPAPI | proposed secret protection | service identity conflict requires proof; compare reviewed Windows Credential Manager integration |

Official references reviewed on 2026-12-05: [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/), [Tauri architecture/license](https://v2.tauri.app/concept/architecture/), [SQLx documentation](https://docs.rs/sqlx/latest/sqlx/). Other dependency license/maintenance checks remain **unverified**; no blanket compatibility claim is made.
