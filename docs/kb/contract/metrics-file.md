---
id: contract/metrics-file
type: contract
title: The file written by --metrics
aliases: [SPEC-07/R21, SPEC-07/R27, SPEC-07/R28, SPEC-07/R29, SPEC-07/R31, SPEC-07/R30]
modules: [relativist-core/src/io/mod.rs]
verified_by:
  - relativist-core/src/io/mod.rs::test_write_metrics_json
  - relativist-core/src/io/mod.rs::test_write_metrics_csv
  - relativist-core/tests/cli_integration.rs::test_local_mode_csv_metrics
depends_on: [contract/grid-metrics]
status: current
---

The extension picks the format: `.csv` gives CSV, anything else (including `.json`) gives JSON, the whole `GridMetrics`
([[contract/grid-metrics]]). The design asked that the metrics be enough to redo every table of the experimental
evaluation. This file is not: it has no sequential time and no peak memory. The detail CSV of `bench` has both
([[contract/bench-cli-and-csv]]).

CSV is one row per round, numbered from 1:

```text
round,agents,local_interactions,border_interactions,border_redexes,partition_time_ms,compute_time_ms,merge_time_ms,bytes_sent,bytes_received,network_send_time_ms,network_recv_time_ms
```

Network columns are 0 in `local`. The CSV has no totals: the separate `*_summary.csv` the design asked for was not built, so totals
come from the JSON or the printed summary.
