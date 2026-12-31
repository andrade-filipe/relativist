---
type: idea
description: "Projected, not measured: 90% delta partition gives c_o/c_r 0.22 (1.39× at w=2) and stateful workers 0.10 (4.44× at w=8)."
serve_quando: ["I need to decide which overhead reduction to build so that distributing finally beats sequential."]
sources: [{ resource: "90037db:docs/roadmap.md#L237-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Scenario | c_o/c_r | w=2 | w=4 | w=8 | Roadmap items |
|---|--:|--:|--:|--:|---|
| v1 | 2.20 | 0.37 | 0.41 | 0.43 | none |
| Delta partition 50% | 1.10 | 0.63 | 0.74 | 0.82 | 2.26 partial |
| Delta partition 90% | 0.22 | 1.39 | 2.13 | 2.90 | 2.26 + 2.35 |
| Stateful workers | 0.10 | 1.67 | 2.86 | 4.44 | 2.26 + 2.34 + 2.35 |
| Break-even threshold | 0.49 | 1.01 | 1.35 | 1.63 | minimum viable |

The minimum viable change is a 77% cut in c_o (to < 0.50), mapped to 2.26 (Delta-Only Protocol): workers keep partition state and only border deltas travel, so per-round overhead goes from O(N) to O(border changes), near zero for EP workloads (no border changes).
