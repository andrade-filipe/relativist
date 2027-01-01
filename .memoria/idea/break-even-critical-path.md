---
type: idea
description: "Delta-only protocol, coordinator-free rounds and delta merge are projected to cut c_o/c_r from 2.2 to ~0.1; only the first has shipped, and the real LAN run is still not done."
serve_quando: ["distribution overhead keeps speedup below 1 and I need to choose what to optimise or measure next"]
sources: [{ resource: "90037db:docs/reference/next-steps.md#L12-L58" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Projection (not measured): `c_o/c_r` 2.2 → ~0.1, speedups ~1.7/2.9/4.4 at w=2/4/8.

| Roadmap | Item | Status | Idea |
|---|---|---|---|
| 2.26 | Delta-only protocol, stateful workers | shipped (D-005) | only border deltas cross the wire; ~30% fewer bytes/round measured |
| 2.34 | Coordinator-free round | helper exists, integration pending | skip the merge when no worker reports border activity |
| 2.35 | Delta-based merge | not yet a distinct module | O(border_changes) instead of O(N) merge |

The byte saving of 2.26 has no empirical payoff yet: on TCP-localhost the CPU cost of the abstraction layers eats it. Crossover is expected at LAN bandwidth ≤ ~156 MB/s (≈1.2 Gbps), which `localhost` does not meet; the source says every real LAN/WAN does. Running Phase 3 on real cabling and publishing the crossover is named the most valuable next contribution (a good first heavy one for someone with a couple of networked machines); see `docs/benchmarks/phase-3-lan.md` and `reproduce_article/scripts/bench_phase3_lan.sh`.
