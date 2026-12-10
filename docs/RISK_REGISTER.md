# Risk register

P01-03 residual risks: a future service identity cannot assume current-user DPAPI access; a same-user malicious process or administrator can read/tamper with owner-scoped local data; SQLite and filesystem changes are not one transaction, so encrypted orphan cleanup remains manual; database-only backups omit credential files and cannot be advertised as portable. Cross-user ACL/DPAPI and Windows 10 qualification remain unverified. See [credential vault](CREDENTIAL_VAULT.md) and [recovery](LOCAL_DATA_RECOVERY.md).

| ID | Severity | Risk and evidence | Mitigation / owner decision |
| --- | --- | --- | --- |
| R-01 | Critical | Service account may not decrypt per-user DPAPI secrets | keep user-owned coordinator until IPC/identity prototype proves safe; ADR-0007 |
| R-02 | High | Device writes can disconnect management path; recovery varies by vendor | L4 operation testing, backup, guard timer and physical recovery matrix |
| R-03 | High | Repository is public; exported configs/credentials can leak | ignore patterns, pre-commit review, protected fixtures and private reporting |
| R-04 | High | Legacy HTTP/SNMPv2c lack confidentiality | disabled default, explicit scope/exception, prefer SSH/HTTPS/SNMPv3 |
| R-05 | Medium | Model names do not prove compatible firmware behavior | exact revision/firmware evidence and Unsupported result |
| R-06 | Medium | Polling/storage may overload devices or SQLite | caps, backpressure, retention and measured P08 load tests |
| R-07 | Medium | Tauri toolchain missing locally | install Rust/MSVC/WebView2 as needed in P01-02 |
| R-08 | Medium | Third-party licenses and owner license undecided | owner decision and SBOM/license review before distribution |
| R-09 | Medium | Future account linking could expose local data | separate consented sync and unlinking; P09 threat review |
| R-10 | Low | L2 discovery may miss isolated/routed segments | explicit coverage limits and manual registration |
