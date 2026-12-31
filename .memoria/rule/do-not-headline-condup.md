---
type: rule
description: "Use ep_5M or dual_22 for headline numbers; condup 1k's 25× over v1 is an artifact of a tiny workload dominated by fixed costs, not of net construction being timed."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L12-L37,L86-L126,L141-L162" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:17:58Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:08Z" }
---
- proven-by: [check](../fonte/conferencia.md)

RF-02: do not lead with condup_expansion. Use ep_5M / dual_22 for headline numbers. condup 1k is the smallest workload, dominated by fixed costs, and v1's value sits below the measurement noise floor. Verdict: explainable.

Median seconds:

| size mode | v1 | v2-pre | v2-post | post/v1 | post/pre |
|---|---|---|---|---|---|
| 1k seq | 0.193 | 0.478 | 0.206 | 1.07 | 0.43 |
| 1k tcp/1 | 0.0021 | 0.054 | 0.054 | 25.47 | 0.99 |
| 1k tcp/2 | 0.0044 | 0.112 | 0.107 | 24.34 | 0.96 |
| 1k tcp/4 | 0.017 | 0.240 | 0.217 | 12.62 | 0.90 |
| 1k tcp/8 | 0.051 | 0.536 | 0.451 | 8.81 | 0.84 |
| 5k seq | 0.194 | 0.470 | 0.211 | 1.09 | 0.45 |
| 5k tcp/1 | 0.007 | 0.062 | 0.059 | 8.87 | 0.94 |
| 5k tcp/2 | 0.008 | 0.126 | 0.111 | 14.40 | 0.88 |
| 5k tcp/4 | 0.018 | 0.244 | 0.220 | 12.48 | 0.90 |
| 5k tcp/8 | 0.066 | 0.543 | 0.462 | 7.04 | 0.85 |

Mechanism: the analysis (2026-05-05) gave two competing hypotheses and called both partly true. The bench scripts contradict the premise of (b), so only (a) stands.

(a) Floor effect: v2 has a fixed per-run cost of ~50 ms, which the analysis calls TCP setup. w=1 takes 54 ms at 1k (53.6 ms) and 59 ms at 5k, nearly flat, with ~5 ms of real work. v1 takes 2 ms (2.1) and 7 ms, scaling with size, with ~2 ms framing. At ep_5M framing is ~1% and the ratio is 1.6×.

(b) Not supported: the analysis suspected that v1's number "did not measure generation", reading v1 sequential 1k (196 ms, against 2 ms for tcp w=1) as including ~190 ms of `con_dup_expansion(1000)` construction. In `bench_docker.sh` and `bench_docker_v2.sh` the net is built beforehand with `relativist generate`, and neither mode times that step:
- Sequential `wall_clock_secs` is the time around the whole `relativist reduce -i` process, read by two separate Python processes. It therefore includes process start-up, file reading and writing, and Python start-up.
- TCP `wall_clock_secs` is `total_time` from the coordinator's `metrics.json`. In the current coordinator that clock starts after the input is loaded and the workers have connected, and it includes partitioning.

So the sequential and TCP values are measured in different ways, and the gap between them says nothing about construction. The analysis TL;DR leaves open that v2 does time generation; the scripts show it does not.
