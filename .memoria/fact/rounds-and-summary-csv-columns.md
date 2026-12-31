---
type: fact
description: "rounds.csv has one row per grid round (grid modes only) and summary.csv one per configuration, with these columns."
sources: [{ resource: "90037db:docs/benchmarks/README.md#L168-L208" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:13Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`rounds.csv`:
```
benchmark,input_size,workers,mode,repetition,round,partition_time_secs,compute_time_secs,merge_time_secs,network_time_secs,border_redexes,border_ratio,agents_at_start,bytes_sent,bytes_received
```

`summary.csv`:
```
benchmark,input_size,mode,workers,repetitions,all_correct,wall_clock_mean,wall_clock_std,wall_clock_median,wall_clock_min,wall_clock_max,mips_mean,speedup_mean,efficiency_mean,overhead_ratio_mean,cv
```
