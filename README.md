# AXENIS LinkOps

**Configure. Connect. Control.**

AXENIS LinkOps is a planned Windows desktop platform for multi-vendor network discovery, inventory, monitoring, diagnostics, topology, IPAM and controlled provisioning. Version 1.0 targets fully local, offline-capable operation. The repository now contains an **unreleased P01-02 desktop foundation**: a Tauri window with a read-only native status command. There is no database, device management or certified hardware support.

Start with [project context](docs/PROJECT_CONTEXT.md), [requirements](docs/PRD.md), [architecture](docs/ARCHITECTURE.md), [roadmap](docs/ROADMAP.md), [implementation status](docs/IMPLEMENTATION_STATUS.md) and [setup](docs/SETUP.md). Contributions follow [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md).

No open-source license has been selected. The owner must decide licensing before third-party contributions or distribution.

## Development

On Windows 10/11 x64, install Node.js 24.15+, pnpm 11.19, Rust 1.100.1 with the MSVC target, Microsoft C++ Build Tools and WebView2. See [setup](docs/SETUP.md) for exact requirements and current verification. From the repository root:

```powershell
pnpm install --frozen-lockfile
pnpm tauri:dev
pnpm typecheck
pnpm lint
pnpm test:web
cargo test --workspace
pnpm build:native
```

The native build uses Tauri's `--no-bundle` option; it does not create a production installer. The browser preview from `pnpm dev` explicitly reports that the Rust runtime is unavailable. Application version `0.1.0` is an internal development version, not a release.

The release executable was launched locally on Windows 11 without Vite; its native status result is shown in the [P01-02 screenshot](docs/evidence/p01-02-native-status.png). Windows 10 and disconnected-host qualification remain future checks.
