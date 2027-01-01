---
type: fact
description: "The data collection plan's `summary.csv` (medians, 95% bootstrap CIs, byte and memory medians) does not match what `bench` writes, which is mostly means plus `cv`, so plots that expect `speedup_median` or `*_ci95_*` find no such columns."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L205-L263" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:13Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The header actually written is in `relativist-core/src/bench/csv.rs`. The plan (`docs/benchmarks/DATA-COLLECTION-PLAN.md`, one row per benchmark, input_size, workers, mode, aggregated from 10 repetitions) also asked for:

- `wall_clock_ci95_lo`, `wall_clock_ci95_hi`: 95% bootstrap CI of the median.
- `mips_median`, `mips_std`.
- `speedup_median`, `speedup_ci95_lo`, `speedup_ci95_hi`.
- `efficiency_median`, `overhead_ratio_median`.
- `peak_memory_median` (bytes), `bytes_sent_median`, `bytes_received_median`.
- `speedup_above_one` (bool: `speedup_median > 1.0`).

It named `n_reps` (should be 10) and `correct_all` (AND of all `correct`); the code calls them `repetitions` and `all_correct`. The plan's figures use these columns as the primary input, so they must be computed from `detail.csv`.
