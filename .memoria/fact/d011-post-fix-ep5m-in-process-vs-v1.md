---
type: fact
description: "After the D-011 fix, in-process ep_con 5M w=2 was ~1.11× v1 by median (~1.05× mean), down from ~1.83× before the fix."
sources: [{ resource: "90037db:docs/benchmarks/d011-perf-fix-verification-2026-05-04.md#L12-L82" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:43Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Pre-fix `2b6528b` (before TASK-0612); post-fix `62de30f` (TASK-0612 + Bug 1 + Bug 2 + AF-2/AF-3 + tests); v1 = tag `v1-feature-complete`. Workload: 5,000,000 ep_annihilation_con redexes, 10,000,000 agents. Inputs `/tmp/r-bisect/ep5m_v1.bin` (380 MB) and `ep5m_HEAD_postfix.bin` (309 MB; v2 wire format is more compact).

Seconds, v1 / post-fix:

| Pass | v1 reps | post-fix reps | median | median ratio | mean | sd | mean ratio |
|---|---|---|---|---:|---|---|---:|
| 1 (3, blocks) | 13.717, 17.484, 20.583 | 19.760, 19.275, 15.703 | 17.484 / 19.275 | 1.103× | | | 1.011× |
| 2 (5, blocks) | 14.25, 14.65, 15.26, 13.46, 12.87 | 12.59, 15.78, 16.17, 15.99, 15.74 | 14.247 / 15.775 | 1.107× | 14.097 / 15.252 | 0.948 / 1.500 | 1.082× |
| 3 (5, interleaved; canonical) | 14.18, 16.63, 16.61, 13.98, 14.22 | 15.62, 19.98, 13.32, 15.89, 15.80 | 14.224 / 15.800 | 1.111× | 15.126 / 16.122 | 1.367 / 2.405 | 1.066× |

The source's aggregate (13 reps each) is 14.247 / 15.775, ~1.11× median and ~1.05× mean; those medians equal pass 2's.

Earlier bisect (BLOCKER 2026-05-04): v1 ~12.0 s, pre-fix ~22.0 s (~1.83×).
