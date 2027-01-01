---
type: fact
description: "On TCP localhost v2 is 1.4–2.0× slower than v1 despite ~30% fewer bytes per round; it is put to win at LAN bandwidth ≤ 156 MB/s (≈1.2 Gbps), not yet published empirically."
sources: [{ resource: "90037db:docs/roadmap.md#L237-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Canonical v2 baseline: `reproduce_article/results/locked/v2_post_d012_baseline_2026-05-05/` (32 distributed slots × 10 reps, all `all_correct=true`).

- **Bytes:** with the delta protocol active, v2 sends 30% fewer bytes per round (28.7 MB vs 41 MB on `ep_500k w=1`), confirming the structural saving of §2.26.
- **Wall clock:** on TCP localhost, v2 is 1.4–2.0× v1. The saved bytes do not pay the CPU cost of the abstraction layers (SPEC-17/18/19/21/22).
- **Per-round decomposition** (D-012 instrumentation): `wall ≈ 47% network + 8% compute + 6% merge + 38% framing/orchestration`.
- **Break-even:** v2 wins at LAN bandwidth ≤ 156 MB/s (≈1.2 Gbps), which every real LAN/WAN meets according to the roadmap. Phase 3 LAN measurement is still required to publish the crossover empirically: `docs/benchmarks/phase-3-lan.md`, Axis 1 and Axis 2.
