# Product requirements

## Outcomes and scope

The operator must discover infrastructure within explicit scopes, identify exact hardware and firmware, maintain an inventory, observe health and topology, diagnose incidents and apply reviewed, recoverable configuration changes. The local edition must remain operational offline.

| Class | Requirement | Phase |
| --- | --- | --- |
| MUST | Local SQLite and offline core functions; no login, cloud dependency or external telemetry | P01–P08 |
| MUST | Explicit discovery scope and bounded resource use | P02 |
| MUST | Device UUID, exact identity, capabilities and evidence-based support level | P02–P03 |
| MUST | Read/write privilege separation and safe provisioning authorization | P06 |
| MUST | Accurate monitoring quality and topology confidence | P04 |
| MUST | Protected credentials, backups, audit records and host verification | P01–P08 |
| SHOULD | Arabic/English, RTL/LTR, keyboard access, dark/light themes | P01–P04 |
| SHOULD | 500-device standard design target, measured before release | P08 |
| COULD | Offline geographic topology | after P04 |
| FUTURE | Optional AXENIS account linking and remote integrations | P09 |
| OUT OF SCOPE | Billing, CRM, subscription sales, vouchers and accounting | all |

Stable IDs and acceptance evidence are in [requirements traceability](REQUIREMENTS_TRACEABILITY.md). The [roadmap](ROADMAP.md) fixes task order. Release acceptance is in [release criteria](RELEASE_CRITERIA.md).

[Network intelligence](NETWORK_INTELLIGENCE.md) defines IPAM, conflict confidence and incident lifecycle.

Unreachable, unknown and unsupported are distinct states. Missing metrics show unavailable or stale with timestamp and reason, never zero. No provisioning step reports success without verification. Loss of internet cannot stop authorized local monitoring. Critical changes require backup and recovery or an explicit block.
