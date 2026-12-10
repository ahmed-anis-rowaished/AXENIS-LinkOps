# Development workflow

P01-03 verification gate: run `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, frontend typecheck/lint/format/tests/build, and a native Windows build/launch/IPC check. Run destructive recovery only on disposable test directories. Record failed checks and reruns; do not substitute browser mocks for native evidence.

Before a task: verify origin, fetch branches, read AGENTS.md/context/architecture/status/roadmap and relevant ADRs; inspect uncommitted changes. Work on the named task branch from main when its prerequisite is merged; when the prerequisite PR is open, stack on its verified head and target that branch. Avoid unrelated files and force push. Use small reviewable commits. Never make a production network change without explicit scope and authorization.

For implementation tasks: write domain contracts before adapters, use synthetic/mock fixtures marked simulated, add meaningful unit/integration/UI tests, run fmt/clippy/build and relevant Windows smoke tests, record actual commands/results, update docs/status and list hardware gaps. Hardware certification needs the exact model/revision/firmware/operation matrix, not CHR alone.

Pull requests contain summary, scope, decisions, validation, security impacts, blockers and next task. Review diff and secret scan before push. Do not merge a phase audit by implication or create a release without its gate.

## Planned component ownership

P01-02 introduced apps/desktop and minimal domain/application contracts. P01-03 adds storage/security and migrations. P02 creates protocols/discovery/core registry. P03 adapters and compatibility metadata. P04 telemetry/topology/service. P05 IPAM/diagnostics. P06 provisioning. P07 further adapters. P08 installer and performance tools. P09 integration only after approval. New crates are justified by real dependency boundaries, not target-tree completeness.

Current commands from repository root: `pnpm install --frozen-lockfile`, `pnpm typecheck`, `pnpm lint`, `pnpm format:check`, `pnpm test:web`, `pnpm build:web`, `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `pnpm build:native`. PowerShell entry points under scripts/ resolve the repository from PSScriptRoot. The native executable remains unsigned and unbundled.
