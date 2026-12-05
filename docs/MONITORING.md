# Monitoring and telemetry

Native scheduler runs independently of UI lifecycle. Proposed configurable intervals: reachability 5–15 s, radio 15–30 s, traffic 15–60 s, CPU/memory 30–60 s, topology 1–5 min, drift 15–60 min. Per-device capability and load policy may lengthen intervals. Use jitter, adaptive scheduling, bounded queues/connections, cancellation, exponential backoff, retry limits, stale detection and load shedding.

Metric envelope: device/interface UUID, definition, typed value, unit, UTC sample time, source, quality (valid, stale, unavailable, unsupported, error), availability reason and observed firmware. Never substitute missing values with zero. Candidate metrics: reachability, latency/loss, RSSI, noise, SNR, CCQ, airMAX quality/capacity, association, TX/RX link rates, actual traffic, Ethernet speed/errors, CPU, memory, uptime and temperature where supported.

Counters retain width and reset epoch. Calculate rate only for monotonic samples with valid interval; distinguish rollover from reboot/reset where evidence permits. Store raw 7 days and hourly aggregates 90 days as **proposed defaults**; test growth, user retention controls and protected export. Do not aggregate quality gaps into valid averages. See [performance targets](PERFORMANCE_TARGETS.md) and [ADR-0012](adr/ADR-0012.md).
