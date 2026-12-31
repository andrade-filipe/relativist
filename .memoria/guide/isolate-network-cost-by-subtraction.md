---
type: guide
description: "Network cost is `t_lan - t_localhost` for the same config, component by component, valid only if binary, features, input, partitioning, reps and BSP mode are identical; only the Axis 1 localhost baseline is locked, the zero-copy one is still pending."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L12-L52" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:13:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:53Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Phase 3 is designed to run BSP on separate physical machines over real Ethernet, exposing what no other mode reproduces: RTT latency, limited throughput, jitter, NIC contention. It turns "a correct distributed IC implementation" into empirical evidence of what grid distribution costs.

For each `(bench, size, workers)`, `t_network = t_lan - t_localhost`, with `t_localhost` from the locked baseline of the same binary and feature set:
- Axis 1 (default build): `v2_post_d012_baseline_2026-05-05`, locked in `reproduce_article/results/locked/`.
- Axis 2 (`--features zero-copy`): planned as `v2_zero_copy_baseline_<date>`, still to be locked. No such folder exists, so the Axis 2 subtraction cannot be done yet.

The TCC article is meant to report it as "custo de rede do grid", per feature set.

Everything but the network must match: binary, features, input bytes, partition strategy, 10 reps, BSP mode (lenient by default). Any drift invalidates the result.

In v2, subtract per component (`compute_time_secs`, `network_time_secs`, `merge_time_secs`, D-012 instrumentation, RF-04/05 closures; these columns are in `rounds.csv`), not just `wall_clock_mean` (in `summary.csv`), to see which phase changes. Reference `ep_500k w=1` localhost: wall 0.460 s; compute 0.10, network 0.39, merge 0.04. On LAN, expect `network` to grow a lot while `compute` and `merge` stay invariant.
