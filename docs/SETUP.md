# Development environment readiness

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

[Tauri's Windows prerequisites](https://v2.tauri.app/start/prerequisites/) require Microsoft C++ Build Tools, WebView2 and an MSVC Rust target. These are P01-02 prerequisites, not reasons to install packages during P01-01. Check the installer feature set and licensing before distribution.
