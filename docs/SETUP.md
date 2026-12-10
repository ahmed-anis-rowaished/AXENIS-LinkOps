# Development environment readiness

## P01-03 local data

Native startup resolves Tauri's user-local application-data directory for `com.axenis.linkops`, then selects `development` for debug or `production` for release. The app creates restricted `data` and `vault` directories; `backups` is created only when a protected snapshot is needed. Never point tests at either runtime directory: Rust tests use `tempfile` directories. A storage error appears as a safe code in the UI and does not reset the database. The release build mode in the status screen describes compilation, not product readiness. See [migrations](DATABASE_MIGRATIONS.md) and [recovery](LOCAL_DATA_RECOVERY.md).

Run `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `pnpm test:web`, and `pnpm build:native` from the repository root. The pinned Rust 1.100.1 satisfies SQLx 0.9.1's Rust 1.94 minimum. No Windows service, login, network adapter or firewall setup is part of this task.

## P01-01 baseline (historical)

Observed on 2026-12-05 in the local Windows workspace. Checks were read-only. No package, PATH, firewall, service, network adapter or VM was changed. Availability does not prove toolchain compatibility.

| Dependency | Detected version / evidence | Status | Required action |
| --- | --- | --- | --- |
| Windows x64 | Windows 11 Pro 10.0.26200, 64-bit | installed | validate Windows 10 target later |
| Git | 2.55.0.windows.3 | installed | none for documentation |
| GitHub repository access | connected GitHub app reports push/admin; local gh signed out | partial | use connector or configure CLI auth before CLI push |
| Node.js | 24.19.0 | installed | verify selected dependency support in P01-02 |
| pnpm | 11.19.0 | installed | lock version after compatibility review |
| Rust / Cargo / rustup | not found on PATH | missing | install stable MSVC toolchain in P01-02 |
| MSVC C++ Build Tools | vswhere returned [] and cl/msbuild absent | missing or undetected | install Desktop development with C++ and recheck |
| Windows SDK | 10.0.19041.0 rc.exe present; other kit folders present | installed, compatibility unverified | confirm compiler/build integration |
| WebView2 Runtime | 144.0.3719.115 registry entry | installed | smoke test with Tauri later |
| OpenSSH Client | ssh.exe present | installed | no device connection in P01-01 |
| VirtualBox | 7.2.22r175245 | installed | verify lab compatibility when authorized |
| MikroTik CHR lab | AKNET-CHR-LAB folder name observed | unverified | verify VM identity/config in later lab task; do not infer live state |
| Wireshark / dumpcap | executables absent from PATH and default directory | missing or undetected | optional diagnostics only |

[Tauri's Windows prerequisites](https://v2.tauri.app/start/prerequisites/) require Microsoft C++ Build Tools, WebView2 and an MSVC Rust target. The baseline above records the pre-install state, not current availability. Check the installer feature set and licensing before distribution.

## P01-02 recheck

| Dependency | Verified version / evidence | Current status |
| --- | --- | --- |
| Windows | Windows 11 Pro x64 10.0.26200 | Verified locally; Windows 10 deferred |
| Git / Node.js / pnpm | 2.55.0.windows.3 / 24.19.0 / 11.19.0 | Installed and used |
| Rustup / Rust / Cargo | 1.29.3 / 1.100.1 / 1.100.1; MSVC target, rustfmt, clippy | Installed and used |
| Microsoft C++ Build Tools | Visual Studio 2022 17.14.45; MSVC 14.44.35207 | Installed and used |
| Windows SDK / WebView2 | SDK 10.0.26100; WebView2 Runtime 144.0.3719.115 | Installed; native window rendered |
| Workspace drive | 28.2 GB free after native release build | Sufficient for current task |
| GitHub access | Git credential manager push and connected GitHub app | Available; local `gh` remains signed out |

On 2026-12-06, the owner-approved installation completed through official WinGet manifests. Visual Studio Build Tools 2022 17.14.45 includes MSVC 14.44.35207 and Windows SDK 10.0.26100; `vswhere` detects the C++ tool workload. Rustup 1.29.3 installed Rust/Cargo 1.100.1 for `x86_64-pc-windows-msvc` with rustfmt and clippy. `rust-toolchain.toml` pins this version and the CI workflow uses the same version. The rustc component archive was downloaded from `static.rust-lang.org` and verified against its published SHA-256 after Rustup's initial download stalled. WinGet verified the Microsoft installer SHA-256. `cargo check --workspace --locked` and six Rust tests passed in the workspace path containing spaces and Arabic characters. No firewall, VM or network adapter was changed. Windows 10 compatibility still needs separate verification.

Project packages install with `pnpm install --frozen-lockfile`; the Tauri CLI is local to apps/desktop. Use `scripts/check-environment.ps1` for a non-mutating recheck. The project path includes spaces and Arabic characters; all entry scripts derive paths from PSScriptRoot.

The P01-02 native build is `pnpm build:native` (Tauri release `--no-bundle`). Its output is `target/release/axenis-linkops.exe`; it is an unsigned development artifact and does not create an MSI or NSIS installer. See [implementation status](IMPLEMENTATION_STATUS.md) for the actual build, IPC and close results.
