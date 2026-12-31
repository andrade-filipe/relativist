---
type: decision
description: "The TCC campaign plan sets 10 reps + 2 warmups, median with bootstrap 95% CI (10,000 resamples), no outlier removal and no significance testing; the bootstrap CI was never implemented."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L12-L54,L55-L89,L281-L341" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:10:51Z" }
---
Campaign statistics (plan v1.1, 2026-04-09, Active).

- **Repetitions:** 10 timed + 2 warmup, as in article Section 4.6. SPEC-09 R30-R31 defaults to 5 (SHOULD 30 for publishable); 5 is only for development/debugging. 10 is enough for bootstrap CIs and tractable (the plan estimates ~1,500 configurations × 12 runs ≈ 18,000 executions).
- **Central tendency:** median for `wall_clock_secs`, `mips`, `speedup`, `efficiency`, `overhead_ratio`. Timings are right-skewed (OS scheduling jitter, cold caches, background processes).
- **CI:** SPEC-09 R32 names mean, std, median, min, max but no CI method. The plan chose bootstrap 95% on the median, 10,000 resamples with replacement, percentiles 2.5/97.5: 10 reps are too few for CLT-based parametric CIs. It was to be computed for `wall_clock_secs`, `speedup`, `mips` and stored in `*_ci95_lo` / `*_ci95_hi` of `summary.csv`.
- **CI, what is in place (2026-12-26):** no `.rs`, `.py` or `.sh` file computes a bootstrap CI, and `summary.csv` has no `ci95` columns. `write_csv_summary` (`relativist-core/src/bench/csv.rs`) emits mean, std, median, min and max for wall clock, only the mean for `mips`, `speedup`, `efficiency` and `overhead_ratio`, plus `cv`. The CIs, and the medians of those other metrics, have to be computed from the per-repetition rows of `detail.csv`.
- **Dispersion:** report std for all timing metrics (comparability), and min/max. CV = std/mean of `wall_clock_secs`; CV > 0.10 emits a high-variance warning (SPEC-09 R34) to investigate noise or non-determinism.
- **Outliers:** none removed. An anomalous rep (e.g. 10× the median) is noted in the analysis and kept.
- **Significance testing:** not applicable, the study is descriptive. The threshold is binary from the data: speedup > 1.0 pays off, ≤ 1.0 does not.
- **Reporting (as planned):** all figures carry 95% CI error bars; tables give median (CI), e.g. "2.15 (1.98--2.31)"; std goes in supplementary columns, not primary figures.
