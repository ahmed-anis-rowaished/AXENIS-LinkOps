# Design system and information architecture

AXENIS LinkOps uses a dense, legible operations interface with dark and light themes. Proposed dark tokens: background #0B1424, surface #17263B, brand #2DD4BF, interaction #3B82F6, text #F1F5F9, secondary text #94A3B8. Semantic states: healthy #22C55E, warning #F59E0B, critical #EF4444, unknown #64748B, information #3B82F6. Pair color with label/icon. Candidate local fonts: Inter and IBM Plex Sans Arabic, subject to redistribution-license check. No CDN dependency.

Design a geometric A made of connected nodes/links as a future standalone icon; no production logo asset is approved. RTL is a full layout direction, not text alignment alone. Preserve technical identifiers, IPs and command fragments as LTR isolates. Keyboard focus, accessible labels, reduced motion, status timestamps and live/simulated banners are required. Read-only and write actions use different affordances and confirmation patterns.

## Workspace contract

Each workspace must offer explicit empty, loading and error states with retry where safe. Phase means earliest intended implementation, not completion.

| Workspace | Purpose and primary actions | Required data; empty/error/loading; risk and navigation | Phase |
| --- | --- | --- | --- |
| Overview Dashboard | health summary, open incidents, jump to detail | devices/metrics/incidents; first-run setup, stale-data warning, skeleton; read-only → monitoring | P04 |
| Discovery Center | authorize scope, scan, review candidates | profiles/observations; no scopes, scan error, progress/cancel; scope authorization → inventory | P02 |
| Device Inventory | search/filter/register/retire | identities/capabilities; empty inventory, partial import, paged loading; retirement confirmation → details | P02 |
| Device Details | inspect identity, interfaces, metrics, actions | device/evidence; unknown model, transport failure, section loading; write gated → provisioning | P03 |
| Live Network Topology | inspect evidence graph and manual links | links/observations; no links, stale evidence, layout progress; manual changes audited → details | P04 |
| Monitoring Center | tune profiles, inspect live/historical data | samples/quality; no polling, gaps, chart loading; local policy change → incidents | P04 |
| Provisioning Center | review/apply/verify/recover job | compatibility/template/backup; no eligible devices, blocked job, step progress; critical write → backups | P06 |
| Configuration Templates | version, validate and compare profiles | templates/capabilities; no templates, invalid parameters, validation progress; write preparation → provisioning | P06 |
| IPAM | allocate/reconcile addresses and VLANs | scopes/allocations; no subnet, conflict uncertainty, scan progress; controlled records → devices | P05 |
| Incidents and Alerts | triage, acknowledge, resolve | events/evidence; no incidents, stale source, list loading; audited actions → diagnostics | P05 |
| Diagnostics | run approved checks and view causal evidence | observations/topology; no evidence, timeout, check progress; bounded read-only → incidents | P05 |
| Configuration Backups | capture, compare, restore proposal | encrypted backups; no backup, integrity failure, restore progress; highly sensitive → provisioning | P06 |
| Sites and Network Profiles | edit scopes and topology context | profiles/sites; first profile, validation error, form loading; scan policy → discovery | P02 |
| Reports | export bounded local summaries | metrics/incidents; no data, export failure, generation progress; sensitive export → settings | P08 |
| Settings | locale, theme, retention, credentials | local settings; defaults, vault failure, save progress; privileged local changes → about | P01–P08 |
| About and Documentation | version, limitations, help | local bundled docs; missing bundle, load failure, loading; read-only → settings | P02 |
