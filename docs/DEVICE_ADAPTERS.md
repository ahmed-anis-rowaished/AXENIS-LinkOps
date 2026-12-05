# Device adapter contract

The domain defines typed identity, capability and result types; vendor adapters implement ports. Split DiscoveryAdapter and ReadAdapter from WriteAdapter. Registration metadata declares manufacturers, models, revisions, firmware ranges, transports, capabilities, limitations, evidence and certification per operation. Match the most specific verified rule; ambiguity returns Unsupported.

Read contract: detect, authenticate, identify, discover capabilities, status, interfaces, neighbors, wireless associations, firmware, configuration retrieval and backup. Write contract: validate profile, preview diff, apply plan, post-verify, recover and controlled reboot. Each method returns Success(data, evidence), Unsupported(reason), Unavailable(cause), Unauthorized, Incompatible, TimedOut or Failed. Unsupported is never success. Calls accept cancellation, timeout, operator scope and correlation ID.

Adapters normalize vendor output into domain fields with provenance. Raw output is bounded, treated as untrusted and kept out of UI HTML. Shared family parsers/transport code avoid duplication, while per-model capability tables gate operations. Authentication lives behind vault/transport interfaces; adapters receive ephemeral handles, never persist secrets. Write methods cannot be reachable through a read-only capability object.

Prior to L4: compare actual firmware/revision, capture backup, build validated plan, show preview, obtain explicit approval, apply with guard timer, verify and persist evidence. Unknown firmware or missing recovery support blocks writes.
