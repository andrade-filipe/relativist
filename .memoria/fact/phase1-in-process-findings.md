---
type: fact
description: "Phase 1 (in-process, 2,260 datapoints) passed G1 100%, showed no speedup with 2+ workers (70–98% overhead) and converged in one round; TCP was expected to add more overhead."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L647-L677" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:11:13Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:46Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Status recorded as complete; full analysis and limitations L1–L5 (Section 3) in `docs/_archive/benchmarks-historical/historical_v1/PHASE1-FINDINGS.md`. The 3,800 datapoints that `docs/benchmarks/README.md` gives for Phase 1 are those of the later `v1_local_baseline` campaign, so the two counts do not conflict.

- G1: all 2,260 datapoints pass.
- No speedup with 2+ workers on any benchmark or size up to 5M interactions; overhead ratio 70–98%, the grid loop (partition/merge/border-resolve) dominating wall clock.
- All benchmarks converge in 1 round: local mode does not exercise multi-round BSP, as expected, since `resolve_borders` handles all cross-partition redexes in one merge step. Phases 2/3 (TCP) were expected to force multi-round behaviour.
- The Haskell super-linear speedup was an O(N²) artifact; the O(1) queue-based `reduce_all` removes the quadratic `findRedexes` that made distribution look beneficial.
- Stability improves with size: expanded sizes (500K–5M) have CV < 5%; original sizes (< 50K) often > 10%.

The archived file later corrected the point about rounds: the single round came from the coordinator draining the whole cascade at merge, not from the lack of TCP. Since v0.10.0-bench, `--strict-bsp` gives multi-round runs in local mode too; the default is still lenient.

Expected impact on Phases 2/3: TCP distribution will add overhead on top of the existing grid overhead. Their value is decomposing overhead by layer (algorithmic, serialization, network), exercising multi-round BSP and validating protocol correctness under real conditions.
