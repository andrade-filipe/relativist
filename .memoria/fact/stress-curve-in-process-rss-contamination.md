---
type: fact
description: "Calling `run_one_sequence` from Rust with reps > 1 carries rep 1's peak RSS into later reps; the bash orchestrator, which forks a child per rep, is the canonical path."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/stress-curve.md#L212-L272" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:19Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`StressCurveDescriptor::run_one_sequence(_, _, _, reps=N>1, _, _)` builds the probe once per sequence. `vmrss_peak_bytes` (`MemoryProbe::peak_bytes()` = `VmHWM`) never decreases within a Linux process, so reps 2..N see rep 1's high-water mark (TASK-0720 BUG-003, Fix-B).

`reproduce_article/scripts/stress_curve.sh` avoids this by fork-execing a fresh child per rep. Use it, not the in-process Rust API. The dispatch code emits `tracing::warn!` when `reps > 1`.

v1 of the campaign does not reset the watermark. A future task may, via `prctl(PR_SET_MM, PR_SET_MM_HWM_RESET, ...)` on Linux or `EmptyWorkingSet` on Windows.
