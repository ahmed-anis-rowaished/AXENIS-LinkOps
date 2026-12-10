# Threat model

Assets: device credentials, network configuration, topology/IPAM, backups, audit history and availability. Trust boundaries: untrusted device response → adapter; React UI → native application; native app → OS vault/SQLite; local user → future service IPC; optional future AXENIS provider → local workspace. Attackers include LAN impersonators, malicious/compromised devices, local unprivileged processes and malicious imported files/dependencies.

| Threat | Required mitigation | Residual verification |
| --- | --- | --- |
| Credential theft or backup disclosure | DPAPI/ACL, ephemeral handles, encrypted backups, redacted logs | test cross-user access and restore |
| Unauthorized config or accidental outage | explicit approval, scoped policy, diff, backup, safe apply/verify/recovery | physical failure injection |
| Malicious device response / XSS | bounded parsing, typed normalization, escaped rendering | fuzz parsers and UI |
| SSH impersonation / TLS interception | host-key pinning and certificate validation; no silent downgrade | key/cert rotation tests |
| Untrusted import / path traversal | schema/size limits, canonical paths, deny escape | malformed import tests |
| Command or SQL injection | structured allowlisted commands, parameters | adversarial input tests |
| Privilege escalation / malicious IPC | named-pipe ACL and peer identity, typed methods, least privilege | cross-user IPC tests |
| Sensitive logging | classification, redaction and retention | log inspection |
| Supply-chain compromise | lockfiles, review, signed releases and SBOM | release audit |
| Polling DoS / unauthorized discovery | explicit scopes, rate/concurrency caps, backpressure | load and scope tests |
| Future identity linking leak | separate linking from sync, explicit consent and outbound allowlist | P09 threat re-review |

No real device, network or production credential was tested in P01-03. Synthetic DPAPI and local SQLite tests cover the current-user foundation only. Same-user process compromise, administrator access, full disk theft without OS volume encryption, and a future service identity remain residual risks. Credential blobs and database backups are DPAPI-bound; active SQLite contents rely on owner ACLs. No claim of cryptographic audit tamper resistance is made. Device recovery and legacy plaintext protocols remain untested.
