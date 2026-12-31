---
type: fact
description: "The network cost of real LAN is network_lan minus network_localhost at the same bench/size/workers and the same delta_mode (false in the locked baseline), taken from rounds.csv or the per-round fields of metrics.json; divided by rounds it gives the effective mean RTT per round."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L432-L526" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:31Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The LAN runbook shows a `metrics.json` with `wall_clock_secs`, `compute_time_secs`, `network_time_secs`, `merge_time_secs`, `total_interactions`, `mips_mean`, `rounds[]` (illustrative values: 0.873, 0.18, 0.62, 0.07, 1234567, 1.41). Of these, the real file has only `total_interactions` and `rounds`, and `rounds` is a count, not an array. It is the serialized `GridMetrics` (`relativist-core/src/merge/types.rs:18`):

- wall clock: `total_time`
- compute: `compute_time_per_round`
- merge: `merge_time_per_round`
- network: `network_send_time_per_round` + `network_recv_time_per_round`

Durations are `{secs, nanos}` objects; sum the per-round lists to get totals.

The baseline is `v2_post_d012_baseline_2026-05-05`. Its `v2_post_d012_baseline_2026-05-05/summary.csv` has `wall_clock_mean` but no compute, network or merge columns. Those are in `rounds.csv` beside it, as `compute_time_secs`, `network_time_secs` and `merge_time_secs`, one row per round and repetition.

Subtract component by component (same bench/size/workers, same `delta_mode`). The runbook says `delta_mode=true`, but the baseline's per-repetition metrics record `"delta_mode": false`.

- `delta_compute = compute_lan - compute_localhost`: expected ~0
- `delta_merge = merge_lan - merge_localhost`: expected ~0
- `delta_network = network_lan - network_localhost`: expected >> 0, **the main measurement**

`delta_network` (seconds) / `rounds` = effective mean RTT per round.
