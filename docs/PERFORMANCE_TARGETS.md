# Preliminary performance targets

Design targets: MVP ~100 devices, standard ~500, extended 1,000+ with suitable hardware. These are **not measured product limits**.

At 500 devices, 10-second reachability yields 50 probes/s; 30-second radio and traffic polls each yield ~17 device polls/s before per-interface fanout. If each device produces 20 metrics every 30 seconds, ~28.8 million samples/day; at even 80 bytes/sample before indexes, raw growth exceeds 2.3 GB/day. This worst-case illustration motivates selective metrics, aggregation and bounded retention; actual byte size and interface count require measurement.

Design controls: per-device and global connection caps, jitter, token buckets, queue backpressure, stale marking, lower-priority poll shedding, circuit breakers and bounded payloads. SQLite composite indexes by device/metric/time and aggregate bucket; batch inserts in short transactions; measure WAL/checkpoint and VACUUM impact. Proposed retention: raw 7 days, hourly 90 days, incident/audit by policy. UI graph uses viewport culling, clustering and incremental ELK layout. Service memory/CPU budgets and traffic overhead must be measured on target Windows hardware and constrained devices before release.
