# Master development roadmap

Only P01-01 is authorized by the source task. Task numbers are stable. Each audit gates the next phase; corrective work receives separate IDs. Milestones indicate targets, not released software.

| Phase / target | Tasks in required order | Audit |
| --- | --- | --- |
| P01 Foundation / v0.1.0 | 01 Master Context & Architecture; 02 Desktop Application Foundation; 03 Local Database & Security; 04 Design System & Application Shell | Audit 01 Foundation Quality Gate |
| P02 Network Core / v0.2.0 | 05 Network Interface Manager; 06 Network Discovery Engine; 07 Protocol & Connection Engine; 08 Device Registry & Capability Engine | Audit 02 Network Core Quality Gate |
| P03 Adapters / v0.3.0 | 09 MikroTik RouterOS 7 Adapter; 10 Ubiquiti airOS M Adapter; 11 airOS AC Gen1 Adapter; 12 airOS AC Gen2 Adapter; 13 Device Management Workspace | Audit 03 Device Compatibility Quality Gate |
| P04 Monitoring & Topology / v0.4.0 | 14 Telemetry Collection Engine; 15 Historical Monitoring; 16 Topology Discovery Engine; 17 Interactive Topology Canvas; 18 Background Monitoring Service | Audit 04 Monitoring and Topology Quality Gate |
| P05 Network Intelligence / v0.5.0 | 19 IP Address Management; 20 IP Conflict Detection; 21 Incident & Alert Engine; 22 Diagnostics & Root Cause Analysis | Audit 05 Network Intelligence Quality Gate |
| P06 Smart Provisioning / v0.6.0 | 23 Configuration Template Engine; 24 Backup & Configuration Diff; 25 Ubiquiti Provisioning Workflow; 26 MikroTik Provisioning Workflow; 27 Safe Apply & Recovery Engine | Audit 06 Provisioning Safety Quality Gate |
| P07 Multi-Vendor / v0.7.0 | 28 TP-Link Pharos Adapter; 29 TP-Link Omada Adapter; 30 D-Link & Generic Devices; 31 Multi-Vendor Compatibility Catalog | Audit 07 Multi-Vendor Quality Gate |
| P08 Production / v1.0.0 | 32 Reporting & Workspace Portability; 33 Performance & Storage Optimization; 34 Security Hardening; 35 Installer & Update System; 36 Final UAT & Production Release | Audit 08 Production Release Quality Gate |
| P09 Future AXENIS / v1.1.0 | 37 Identity Architecture Review; 38 Authentication Provider; 39 Secure Desktop Login & Session Management; 40 Local Workspace Account Linking; 41 Offline Sessions & Account Unlinking | Audit 09 Integration Security Quality Gate; deferred until 1.0 approval |

There are 36 local implementation prompts and 8 local audits; P09 adds 5 prompts and 1 audit, for 50 prompts/audits in total. P01 is not complete after task 01.

## Audit evidence

Audit 01: boundaries, documentation, base UI/storage/security tests. Audit 02: authorized scanning, protocol errors, registry identity. Audit 03: exact model/firmware compatibility and hardware evidence. Audit 04: scheduler reliability, evidence graph and service IPC. Audit 05: scoped IP uniqueness and incident accuracy. Audit 06: backup, approval, safe apply and recovery under faults. Audit 07: vendor matrix, unsupported-operation honesty. Audit 08: offline installer, security, performance, UAT and release. Audit 09: optional identity isolation, unlinking and no implicit sync.
