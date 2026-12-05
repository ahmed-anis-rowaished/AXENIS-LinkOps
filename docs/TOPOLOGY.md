# Evidence-based topology

Graph views: physical, logical, wireless, VLAN, site and optional offline geographic. Nodes include managed, unknown and manually represented unmanaged segments. Edges store source/destination device UUIDs, optional interface IDs, type, state, source, evidence IDs, confidence, first/last observed UTC, manual override and staleness.

Confidence classes: **Confirmed** requires corroborating compatible evidence (for example both-end LLDP and port identity); **Inferred** is plausible from one-sided neighbor/FDB/association evidence; **Manual** is operator-entered and must not imply physical verification; **Unknown** has insufficient evidence. No inferred edge is rendered as verified physical cabling. Evidence expires by source TTL; stale edges remain visible with age. Manual overrides keep original observations and an audit record.

Graph algorithm supports cycles, redundant links, disconnected components and unmanaged segments. An unreachable device means its own probes failed; an unreachable upstream path is a hypothesis supported by simultaneous downstream failures and topology evidence. Incident reasoning carries confidence and alternative causes. Render large graphs with viewport clustering and incremental layout; do not claim measured scale yet.
