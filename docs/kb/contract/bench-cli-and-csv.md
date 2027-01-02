---
id: contract/bench-cli-and-csv
type: contract
title: The bench subcommand and its CSV files
aliases: [SPEC-09/R1, SPEC-09/R3, SPEC-09/R6, SPEC-09/R20, SPEC-09/R23, SPEC-09/R26, SPEC-09/R33, SPEC-09/R39, SPEC-09/R39a, SPEC-09/R39b, SPEC-09/R40, SPEC-09/R42, SPEC-09/R47, SPEC-09/R49]
modules: [relativist-core/src/bench/suite.rs, relativist-core/src/bench/csv.rs, relativist-core/src/config.rs]
verified_by:
  - relativist-core/src/bench/suite.rs::test_suite_sequential_only
  - relativist-core/src/bench/suite.rs::test_suite_with_grid
  - relativist-core/src/bench/suite.rs::test_speedup_computed_correctly
  - relativist-core/src/bench/suite.rs::test_aggregate_basic
  - relativist-core/src/bench/csv.rs::detail_csv_header_locks_29_columns_spec_09_r39a
depends_on: [concept/benchmark-suite, decision/benchmark-methodology]
status: current
---

`relativist bench` (a subcommand, not the separate binary of the design). Defaults: all benchmarks, `--workers 1,2,4,8`,
`--mode local`, `--warmup 2`, `--repetitions 5`. `--sizes`, `--strict-bsp`, `--max-rounds`, `--skip-g1` (counts only),
`--chunk-size`, `--recycle-policy`, `--representation`, and one CSV path per file.

The harness measures the in-process grid in every non-sequential mode, and the row still carries the mode asked for: a `tcp_*`
label from `bench` is not a TCP measurement. Runs over real TCP are driven by the scripts in `reproduce_article/scripts/`, which
start a coordinator and workers. `--mode sequential` runs only the baseline. With one worker the grid reduces without split or merge
([[contract/grid-loop]]), so that row does not show the cost of partitioning, which the design wanted it to isolate.

Files, comma separated, dot decimals, readable by pandas:
- **detail** (`--csv-detail`): one row per benchmark, size, mode, workers, repetition. The original 22 columns are frozen; newer ones
  are appended to the right so old and new files still join on that key.
- **rounds** (`--csv-rounds`): one row per round, so no vector is packed into a cell.
- **summary** (`--csv-summary`): mean, standard deviation, median, min, max of wall time, means of the derived metrics, and `cv`.

```text
relativist bench --benchmark ep_annihilation --sizes 1000 --workers 1,2 --csv-detail d.csv
```

Derived values are computed by the harness, never by the reader: speedup uses the **median** sequential time; the sequential row has
speedup 1, efficiency 1, overhead 0 by convention (formulas in [[concept/benchmark-metrics]]). Not built: bootstrap intervals,
per-worker statistics, a reported break-even size.
