# Security architecture

Local operation has no login in 1.0, but all mutating device actions still need an explicit operator action, scope and audit context. Windows identity/ACLs protect workspace files. The UI does not receive raw vault secrets. Device credentials use Windows DPAPI or a reviewed equivalent, with per-user scope initially proposed; bind metadata to device/purpose, minimize secret lifetime in memory, zeroize where supported, rotate/revoke and never log secrets.

SSH host keys are pinned and changes block operations pending operator review. TLS certificates are validated by default; insecure legacy exceptions are explicit, scoped and audited, never silent. Imported profiles, config exports and device text are untrusted: size limits, schema validation, path canonicalization, parameterized SQL, structured command construction and escaped UI rendering. Backups are encrypted before disk writes and protected with OS ACLs; exports need an explicit destination and warning.

Future service boundary: only a verified Windows identity may connect to local named-pipe IPC; server rechecks authorization and rejects arbitrary commands. Service account choice must solve DPAPI user-scope incompatibility before credential access transfers. UI session closing cannot grant a background process extra authority. One coordinator owns writes and database access. [Threat model](THREAT_MODEL.md) tracks controls and residual risks.

No remote telemetry, cloud authentication or data upload in 1.0. Future account linking must not trigger synchronization. Dependency integrity, SBOM/license review, signed installer and update verification are release gates. The architecture documents requirements, not controls already implemented.
