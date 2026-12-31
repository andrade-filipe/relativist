---
type: idea
description: "Under `--strict-bsp`, round counts are fixed by topology, so LAN runs can expose the RTT added to each round."
serve_quando: ["I want to measure what each synchronisation round costs on a real network"]
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L12-L52" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`--strict-bsp` (SPEC-05 R30a), validated in Phase 1, gives `cascade_cross(N)` = N rounds with `workers >= 2` and `dual_tree(d)` = d rounds. On LAN the counts stay the same but each round includes a real RTT:

```
t_round_lan ≈ t_round_localhost + RTT_round
            ≈ t_round_localhost + 2 * RTT_wire * (split_msg + merge_msg)
```

This characterises the grid protocol under a realistic network.
