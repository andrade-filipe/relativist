---
type: idea
description: "Show G1 pass counts, per-profile speedup lines including the losing one, per-round phase stacks, border ratio and a break-even plot against a 1.0 line."
serve_quando: ["I have benchmark CSVs from distributed runs and must choose which charts show honestly where distribution pays off and where it loses."]
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L264-L280,L281-L341" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:10:51Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:09Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Figure and table plan for article Section 5. This is a plan (`docs/benchmarks/DATA-COLLECTION-PLAN.md`, 2026-04-09), IDs in expected article order. Note that the later D-011 analysis (`docs/analysis/D011-final-baseline-analysis-2026-05-04.md`, section 6, items 5 and 6) advises against leading with `condup_expansion` (dominated by fixed costs at small N) and against presenting strong-scaling speedup curves (w=8 is slower than w=1 on a single host).

| ID | Source | Content | Filter | Purpose |
|---|---|---|---|---|
| Tab 1 | detail.csv | pass/fail counts per benchmark | all | G1 check; zero failures confirms it (SPEC-01 G1, SPEC-09 R4-R5) |
| Fig 1 | summary.csv | line: `speedup_median` + CI vs workers 0,1,2,4,8 | Profile A, largest size each | does distribution work for independent redexes? |
| Fig 2 | summary.csv | same | Profile B: CON-DUP 5K, MixedNet 1K (the caption says 3 lines but lists 2) | expansion/collapse, key TCC contribution |
| Fig 3 | summary.csv | same | Profile C, largest | worst case; DualTree expected < 1.0, honest reporting |
| Fig 4 | rounds.csv | stacked bar per round: partition + compute + merge + network | CON-DUP 5K, 4 workers, median rep | where each round's time goes (BSP anatomy, DISC-006 v2) |
| Fig 5 | rounds.csv | line: `border_ratio` per round | DualTree d=14 vs CON-DUP 5K, 4 workers | DualTree ~50% constant; CON-DUP starts 0% and grows; why C is adversarial |
| Fig 6 | summary.csv | line: `mips_median` vs workers | all profiles, largest, Local | absolute throughput, position in the MIPS spectrum |
| Fig 7 | summary.csv | `speedup_median` vs input_size (log), line at 1.0 | A + B, workers=4, Local | break-even size; key contribution for Z7 (granularity) |
| Tab 2 | summary.csv | speedup, MIPS, efficiency, `overhead_ratio` | best (highest speedup) config per profile | results at a glance |
| Tab 3 | separate analysis | Haskell vs Rust trend arrows | TreeSum + DualTree, shared sizes | qualitative comparison; explains loss of super-linear speedup |

Production, as planned: error bars from `*_ci95_lo` / `*_ci95_hi`; Profile A green, B blue, C red everywhere; only Fig 7 has a log axis; the plan assigns plotting to `scripts/plot_results.py` reading the CSVs (the Rust binary draws nothing). For Fig 4 take the rep whose `wall_clock_secs` is closest to the configuration's median.

Not in place (2026-12-26): `summary.csv` has no `speedup_median`, `mips_median` or `ci95` columns (it has `speedup_mean` and `mips_mean`), so those values must be computed from `detail.csv`; and `plot_results.py` is not in the repository.
