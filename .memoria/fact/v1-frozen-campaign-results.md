---
type: fact
description: "The frozen v1 results show zero correctness failures in 4,200 executions (Phase 1 3,800 reps, Phase 2 400 reps, Phase 3 LAN pending), but not all were checked by full isomorphism."
sources: [{ resource: "90037db:docs/benchmarks/README.md#L168-L208" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:10:51Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:09Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Frozen results:

| Campaign | Reps | Wall clock | Status |
|---|---|---|---|
| Phase 1 (in-process) | 3,800 | 11 min 39 s | complete |
| Phase 2 (Docker) | 400 | 43 min 42 s | complete |
| Phase 3 (LAN) | — | — | pending |

The property under test is `reduce_all(net) ≅ run_grid(net, n)`, structural isomorphism modulo ID renaming. `docs/benchmarks/README.md` says every datapoint is checked with it, but the campaign's `manifest.md` records three levels of check:

- **Full G1 (`nets_isomorphic`):** the Phase 1 grid runs, including `condup_expansion` at 100, 500, 1000 and 5000, except the two sizes below.
- **Weak check (`--skip-g1`):** `condup_expansion` at 10000 and 50000. The manifest describes it as agent count + rule tally equality; the current code (`nets_match_counts`) compares live-agent counts per symbol, a necessary but not sufficient condition for isomorphism.
- **Count check via `relativist inspect`:** all Phase 2 Docker runs, comparing only agent count and redex count with the sequential reference output.

Sequential rows are the baseline itself, not an independent check.

Data, with SHA-256 checksums and provenance manifest: `reproduce_article/results/locked/v1_local_baseline/`.
