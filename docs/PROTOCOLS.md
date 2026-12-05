# Network transport architecture

All probes need operator-approved profile scope, deadline, cancellation, bounded per-device/global concurrency, structured errors and audit correlation. Defaults are design proposals pending lab measurement: 2-second connect/read timeout, one retry for read-only transient failures with jitter, no automatic retry for writes; at most 4 concurrent operations per device and 32 globally. Never expand to routed/isolated VLANs silently.

| Transport | Use and environment | Privilege/auth, security and lifecycle | Candidate, license and verification |
| --- | --- | --- | --- |
| ICMP | reachability on approved Windows networks | Windows ICMP API preferred; no auth, host filtering possible; short request/response | Windows API or reviewed Rust wrapper; verify firewall behavior and license |
| ARP | local segment observation | OS neighbor cache may be stale; raw capture can need driver/admin; never cross routed VLAN | Windows IP Helper API first; Npcap optional ADR; verify segment behavior |
| SNMPv2c | legacy read metrics only | community secret, no encryption/integrity; explicit exception, no writes; bounded PDU | snmp crate review pending; test OIDs and secret handling |
| SNMPv3 | preferred SNMP read metrics | authenticated/encrypted mode required; engine/time synchronization; session timeouts | crate interoperability/license review pending; physical test |
| SSH | initial RouterOS-compatible read/write | vault auth and pinned host key; TOFU only by explicit operator confirmation; pool bounded sessions | russh/ssh2 candidates, license and algorithm review pending |
| HTTPS | device web/REST APIs | validate chain/name or explicit pin; no silent cert bypass; cookie/session cleanup | reqwest/rustls candidate; inspect device TLS support |
| HTTP | explicitly approved legacy lab only | plaintext credentials/configuration risk; disabled by default, high-risk warning | standard client; no production default |
| RouterOS API | optional RouterOS management | disabled in reference; explicit enabling outside app; plaintext unless protected channel | protocol implementation review; model/firmware lab test |
| API-SSL | optional RouterOS management | verify certificate/name and credentials; no automatic service enabling | reviewed client candidate; test RouterOS versions |
| RouterOS REST | optional HTTPS RouterOS v7 | HTTPS validation; actual endpoint/permission compatibility must be verified | HTTPS client; CHR then physical test |
| LLDP | local neighbor topology | device tables via managed transport preferred; passive capture needs driver and local link | no mandatory capture; verify TTL/port mapping |
| CDP | local neighbor topology | proprietary observations untrusted; same capture limitation | parser review and device evidence required |
| MNDP | MikroTik local discovery | L2/broadcast scope, spoofable; corroborate identity | protocol parser review; CHR/physical test |
| Vendor interfaces | model-specific status/config | transport and auth declared per adapter; no default-credential attempts | per-family license/security review and hardware matrix |

Error types: Timeout, Cancelled, ScopeDenied, AuthenticationFailed, HostIdentityChanged, Unsupported, ProtocolViolation, RateLimited, Unreachable and Partial. Retry only transient read errors; use exponential backoff and circuit breakers. Explicit close/logout and idle expiry prevent leaked sessions. Discovery broadcasts, packet capture and raw sockets may require Npcap or elevated privileges; no mandatory capture driver is approved. Prefer OS APIs and device-reported tables. See [ADR-0005](adr/ADR-0005.md).
