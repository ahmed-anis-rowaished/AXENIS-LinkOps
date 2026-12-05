# Discovery architecture

Pipeline: enumerate local interfaces → validate operator-approved CIDR/VLAN/site scope → schedule bounded probes → record immutable observations → correlate identities → request operator registration. Sources may include ICMP, OS ARP cache, SNMP identity, RouterOS neighbor and DHCP/bridge tables, wireless associations, vendor-specific mechanisms and manual registration. A source is evidence, never a sole assertion of management capability.

Discovered means an observation exists; Identified means reliable model/revision evidence; Managed means authorized credentials and readable operations; Monitored means a polling profile is active; Unreachable means current probes fail; Unknown means identity cannot be established. These states can overlap where appropriate and do not imply support levels above the evidence.

Each observation records source, interface, scope, address/MAC, remote identifier, time, TTL, confidence, raw-evidence hash and probe result. Correlation prefers stable serial/board/MAC sets with conflict review; IP reuse cannot merge devices automatically. Scan job stores approved CIDRs, operator, rate, concurrency, expiry, cancellation and audit ID. Reject out-of-scope targets, broadcast floods, default-credential tests and brute-force authentication. Use bounded work queues and per-scope rate limiting; pause on errors or device distress.

L2 mechanisms operate only on reachable local broadcast domains; they do not cross routed or isolated VLANs. Reachability is not authorization. Mock and lab scans must be visibly marked. No network scan occurs in P01-01.
