---
type: fact
description: "All four D-011/D-012 runs share machine and toolchain, so wall-time deltas come from code paths; only host-side v2-post used target-cpu=native."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L12-L37,L38-L85" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:29Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| | v1 | v2 pre-fix | v2 d011-final | v2 post-d012 (canonical) |
|---|---|---|---|---|
| Run date | 2026-04-11 | 2026-05-02 | 2026-05-05 am | 2026-05-05 pm |
| HEAD | `8529dd5` (`v0.10.0-bench`) | pre-`62de30f` | `b079cdc` | `e6ff6bb` (develop, post-D-012 close paperwork) |
| Failures | 0 | 4 (5M w=1/2/4, dual_22 w=2) | 0 | 0 |
| Datapoints | 400 | ~370 | 400 | 400 |
| network/compute time | yes | yes | NO | yes |
| TCP `mips_mean` | no (0) | no | no | yes |

- All: Lenovo T14 i7-1365U 32 GB, rustc 1.94.1, Ultimate Performance power plan (canonical run also had battery saver explicitly disabled), Docker TCP-localhost plus native sequential, 10 reps × (32 distributed + 8 sequential).
- No run has sequential `mips_mean` (follow-up `D-012-FU-SEQ-MIPS`).
- Elapsed time and thermal state add noise (CV up to 9%), not the systematic 1.5–2× TCP gap.
- v2-post used `RUSTFLAGS='-C target-cpu=native'` only for the host rebuild; the Docker build in `bench_docker_v2.sh` uses default release flags. So sequential rows benefit and distributed rows do not. v1 had no such flag. Pre vs post (both Docker) is unaffected; v2 vs v1 may slightly favor v2 on sequential rows, a small bias since v2 sequential is mostly within ±10% of v1.
