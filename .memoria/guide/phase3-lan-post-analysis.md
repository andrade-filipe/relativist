---
type: guide
description: "After LAN runs, compute and merge deltas vs localhost should be ≈0, network should dominate the wall delta, and a negative wall delta is a bug. Wall means come from summary.csv, component times from rounds.csv."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L686-L734" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:31Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:53Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Three figures for TCC Section 5 (Results):
1. Overhead decomposition, stacked bars per `(bench, W)`: `t_seq` / `t_local − t_seq` / `t_localhost − t_local` / `t_lan − t_localhost`.
2. LAN speedup ceiling: speedup vs workers, one line per mode (`local`, `tcp_localhost`, `tcp_network`).
3. Per-round RTT (strict BSP): `rounds` on x, `t_round_lan / t_round_localhost` on y.

Subtraction, with both campaigns under `reproduce_article/results/locked/` (the LAN folder is the runbook's planned name; no such folder is there yet):
- **Wall:** join the baseline `v2_post_d012_baseline_2026-05-05/summary.csv` (rows `tcp_localhost`) with `v2_lan_axis1_<date>/summary.csv` (rows `tcp_network`) on `(benchmark, input_size, workers)`; subtract `wall_clock_mean`.
- **Components:** `summary.csv` has no compute, network or merge columns, so the runbook's Python example, which reads `compute_time_mean`, `network_time_mean` and `merge_time_mean` from it, fails as written. Use `rounds.csv` of each campaign: it has `compute_time_secs`, `network_time_secs` and `merge_time_secs`, one row per round and repetition. Sum the rounds of each repetition, average over repetitions, then join on the same key and subtract.

Sanity checks:
- `d_compute ≈ 0`: reduction runs on the local CPU. Drift > 10% suggests different thermal envelopes between machines.
- `d_merge ≈ 0`: merge is local CPU on the coordinator.
- `d_network > 0` and dominates `d_wall`: expected.
- `d_wall < 0`: bug; investigate (cache effects, different repos).
- `network_frac = network_lan / wall_lan` in `[0.5, 0.95]` for large partitions; lower for micro benches such as `condup_expansion 1k` (D-011 RF-02).

For Axis 2, compare `axis2_lan` vs `axis1_lan`: the runbook expects `d_compute` negative (no deserialization) and `d_network` slightly positive (archive larger than bincode). That presumes rkyv frames are sent; in the current code the coordinator and worker send bincode even with `--use-zero-copy`.
