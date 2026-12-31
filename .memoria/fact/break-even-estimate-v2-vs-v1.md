---
type: fact
description: "Estimated from localhost data, v2's byte saving beats its extra CPU on any link slower than ~156 MB/s (≈1.2 Gbps); not yet measured on a LAN."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L224-L261" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:46Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

c_o = per-round overhead the distributed protocol adds over sequential; c_r = per-round work distribution can amortize over W workers. Break-even: c_o/c_r = 1/(W-1), where wall_seq ≈ wall_dist.

ep_5M w=1 minus sequential, R≈30 rounds:
- v1: 3.17 − 2.49 = 0.68 s, ≈23 ms/round.
- v2: 5.70 − 2.71 = 2.99 s, ≈100 ms/round (4.4× v1).

v2 sends 28.7 MB/round vs 41 MB, saving ~12 MB. It beats v1 when 0.077 s (extra CPU) ≤ 12 / B, so B ≤ 156 MB/s: most enterprise LAN and all WAN. At 100 Mbps (12.5 MB/s) it saves 0.96 s/round, ~29 s over 30 rounds. This is a crossover against v1, not against sequential.

Caveats:
- The 12 MB saving is from uncontended localhost (and from ep 500k w=1, round 0, as RF-03 shows, while the overhead is from ep 5M). A real LAN may shrink it (already-compressed wire) or amplify it (head-of-line blocking).
- 100 ms/round is i7-1365U with Docker; a stronger CPU lowers it, an IoT-class node raises it.
- The whole `wall_dist − wall_seq` delta is assumed to be transport plus coordinator, possibly optimistic. The source's reason (RF-04, no network timing) is superseded: D-012 closed it on 2026-05-05 (RF-04 closure, commit `fd2cafe`).

The central c_o/c_r argument is not invalidated by v2 losing on localhost. Phase 3 LAN data is needed for the empirical signature ARG-006 / ARG-007 require.

Sources, all in `docs/analysis/D011-final-baseline-analysis-2026-05-04.md`: §4 (the estimate and its caveats), RF-03 (the 28.7 MB and 41 MB measurement), RF-04 and the opening summary (the D-012 closure).
