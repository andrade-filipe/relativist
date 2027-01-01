---
type: decision
description: "Partitions serialize only live agents (CompactSubnet) and the payload cap is 1 GiB, because a 256 MiB cap plus dense padding blocked 4 of 40 Phase 2 configs."
sources: [{ resource: "90037db:docs/benchmarks/limitations.md#L12-L59" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:43Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Symptom (v0.9.0): `DEFAULT_MAX_PAYLOAD_SIZE` = 256 MiB (`src/protocol/frame.rs`) blocked `dual_tree=22 w=1` and `ep_annihilation_con=5M w={1,2,4}`.
- Cause 1: `ContiguousIdStrategy` gave high IDs to the last worker, forcing a full-size `Vec<PortRef>` with few live slots.
- Cause 2: the cap was an anti-DoS guard rail with no counterpart in the confluence property.
- Fix: `CompactSubnet` (`src/partition/compact.rs`) with `serialize_with`/`deserialize_with` on `Partition::subnet` sends live agents as `(id, agent, [ports; 3])` and rebuilds a dense arena on receipt; roundtrip preserves `agents`, `ports`, `redex_queue`, `next_id`, `root` byte for byte. Cap raised to 1 GiB.
- Result: Phase 2 40/40 with G1 = 100%, 40–100% speedup gains where padding dominated (`reproduce_article/results/post_fix/B3_comparison.md`).
