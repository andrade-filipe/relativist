---
type: fact
description: "With O(N) reduction and O(N) partition/merge, speedup = 1/(c_o/c_r + 1/w), so N cancels and speedup > 1 needs c_o/c_r < (w-1)/w."
sources: [{ resource: "90037db:docs/roadmap.md#L237-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`T_seq = c_r·N`; `T_dist = c_o·N + c_r·N/w`; `Speedup = 1/(c_o/c_r + 1/w)`, where `c_r` is per-agent reduction cost and `c_o = c_partition + c_merge`.

Calibration, `ep_annihilation_con`, Phase 1 local, w=2:

| N | c_r µs/agent | c_o µs/agent | c_o/c_r | S_max (w→∞) |
|--:|--:|--:|--:|--:|
| 1,000 | 0.137 | 0.202 | 1.47 | 0.68 |
| 10,000 | 0.126 | 0.225 | 1.79 | 0.56 |
| 100,000 | 0.128 | 0.278 | 2.17 | 0.46 |
| 10,000,000 | 0.347 | 0.791 | 2.28 | 0.44 |
| 50,000,000 | 0.409 | 0.885 | 2.17 | 0.46 |

At large scale c_o is 2.0–2.3× c_r, so maximum speedup is 0.44–0.46. The ratio worsens with size through cache effects (nets exceed L3).

Needed for speedup > 1, against a current 2.2: w=2 < 0.50 (77% overhead cut); w=4 < 0.75 (66%); w=8 < 0.88 (60%).

The cause is architectural: the v1 coordinator rebuilds the whole net every BSP round (`split` + `merge` are O(N)), while IC reduction is O(N) with very small constants (fast pointer swaps).
