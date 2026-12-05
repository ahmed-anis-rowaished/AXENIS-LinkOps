# Test plan

P01-01 validates document existence, links, IDs, task counts, ADR fields, security claims, Git diff and secret patterns. No application build or hardware tests apply.

Implementation tests: domain invariants (identity, scope, role capabilities); SQL migration rollback/foreign keys/WAL; vault cross-user access and secret redaction; protocol timeout/cancel/host identity; discovery scope/rate limits; adapter malformed output and unsupported operations; telemetry resets/gaps/backpressure; topology confidence/staleness; IP scope conflicts; provisioning preview/apply/fault recovery; UI RTL/keyboard/accessibility; Windows installer/offline and service lifecycle. Use synthetic fixtures with explicit labels, mock device endpoints and controlled CHR lab; never pass simulated evidence as hardware certification.

Physical matrix records manufacturer, exact model, hardware revision, firmware build, transport, operation, lab topology, expected/observed result, evidence hash, operator/date and recovery outcome. L5 is awarded per tuple and operation after repeatable physical tests. Production network testing needs separately approved scope.
