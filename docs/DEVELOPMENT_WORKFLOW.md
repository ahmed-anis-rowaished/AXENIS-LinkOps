# Development workflow

Before a task: verify origin, fetch branches, read AGENTS.md/context/architecture/status/roadmap and relevant ADRs; inspect uncommitted changes. Work on the named task branch from main; avoid unrelated files and force push. Use small reviewable commits. Never make a production network change without explicit scope and authorization.

For implementation tasks: write domain contracts before adapters, use synthetic/mock fixtures marked simulated, add meaningful unit/integration/UI tests, run fmt/clippy/build and relevant Windows smoke tests, record actual commands/results, update docs/status and list hardware gaps. Hardware certification needs the exact model/revision/firmware/operation matrix, not CHR alone.

Pull requests contain summary, scope, decisions, validation, security impacts, blockers and next task. Review diff and secret scan before push. Do not merge a phase audit by implication or create a release without its gate.

## Planned component ownership

P01-02 introduces apps/desktop and minimal domain/application contracts. P01-03 introduces storage/security and migrations. P02 creates protocols/discovery/core registry. P03 adapters and compatibility metadata. P04 telemetry/topology/service. P05 IPAM/diagnostics. P06 provisioning. P07 further adapters. P08 installer and performance tools. P09 integration only after approval. New crates are justified by real dependency boundaries, not target-tree completeness.
