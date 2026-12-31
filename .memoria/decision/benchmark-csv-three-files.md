---
type: decision
description: "Per-round vectors are not embedded in CSV: the campaign writes detail.csv (one row per execution, now 32 columns), rounds.csv (per round) and summary.csv (per configuration)."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L12-L54,L147-L204" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:11:13Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:46Z" }
---
- proven-by: [check](../fonte/conferencia.md)

SPEC-09 R18 puts `Vec<f64>` per-round fields in `BenchmarkResult` (e.g. `partition_time_per_round`, `border_redexes_per_round`). CSV cannot hold variable-length vectors, and JSON arrays in columns complicate pandas/R parsing. So three files replace SPEC-09's single file (SPEC-09 R39 now requires the three): `detail.csv` (scalar aggregates per execution), `rounds.csv` (one row per round per execution), `summary.csv` (pre-aggregated per configuration). Comma delimiter, UTF-8, dot decimals, loadable by `pandas.read_csv()`.

`detail.csv` has one row per (benchmark, input_size, workers, mode, repetition). The plan of 2026-04-09 had 22 columns; `relativist-core/src/bench/csv.rs` now writes 32, in this order:

- `benchmark` string (e.g. "ep_annihilation", "condup_expansion", "dual_tree"; the plan wrote "EP-ERA", "CON-DUP", "DualTree"); `input_size` u32 (pairs for EP, depth for DualTree, items for TreeSum)
- `mode` string: "sequential", "local", "tcp_localhost", "tcp_network" (the plan wrote "Sequential", "Local", "TcpLocalhost", "TcpNetwork"); `workers` u32 (0 = Sequential); `repetition` u32 (0-9 with the campaign's 10 repetitions)
- `correct` bool (G1 verification); `wall_clock_secs` f64; `total_interactions` u64; `mips` f64; `rounds` u32 (0 for Sequential)
- `speedup` f64 = T_seq_median / T_this; `efficiency` f64 = speedup/workers (both 1.0 for Sequential)
- `overhead_ratio` f64 = 1.0 - T_compute/T_total (0.0 for Sequential)
- `peak_memory_bytes` u64 (peak RSS); `bytes_sent`, `bytes_received` u64 (0 for Sequential/Local)
- `con_con`, `dup_dup`, `era_era`, `con_dup`, `con_era`, `dup_era` u64
- appended after the plan (SPEC-09 R18a–R18g): `peak_memory_during_construction`, `peak_memory_during_reduction` (both blank where the probe is unavailable, outside Linux), `agent_count_at_construction_complete`, `live_agent_count_watermark`, `representation` ("dense" or "sparse"), `chunk_size` (blank on the eager path), `recycle_policy`
- appended for the stress curve (D-014): `vmrss_peak_mb`, `vmrss_current_end_mb`, `stop_reason`

`bench_docker_v2.sh` writes its own `detail.csv` with only the first 22 of these columns, in the same order. Read the columns by name, not by position.

Example from the plan, in the plan's order (memory and bytes before `speedup`), which is not the order written today: `EP-ERA,10000,Local,4,3,true,0.002341,10000,4.27,1,0,0,0,2.15,0.537,0.12,0,0,10000,0,0,0`
