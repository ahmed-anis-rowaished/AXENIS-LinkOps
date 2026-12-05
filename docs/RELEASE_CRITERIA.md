# Release and phase gates

Each phase audit in [roadmap](ROADMAP.md) requires actual test evidence, failure disposition, security review, status update and approved scope. Documentation alone completes only P01-01, not P01, v0.1.0 or 1.0.

Version 1.0 gate: Windows 10/11 x64 installation and offline operation; all core functions without account/server/internet; SQLite migration/backup/restore; vault, SSH/TLS and IPC security tests; authorized discovery; honest support levels; monitoring quality and retention; topology evidence; safe apply/recovery on certified operations; 100/500-device load evidence and extended target assessment; accessibility/RTL UAT; dependency/license/SBOM review; signed packages if signing infrastructure exists; no critical open security defects. The release requires Audit 08 approval.

P09 must wait for 1.0 approval and a fresh identity/privacy threat review. No account-linking code or cloud contract is implied by 1.0.
