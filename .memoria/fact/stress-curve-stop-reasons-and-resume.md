---
type: fact
description: "StopRule trips on RSS above 0.80 of RAM, an OOM exit code, or the wall budget (5 min in-process, 7m30s docker), but `stress_curve.sh` ignores it and still runs larger N; `--resume` does not detect a truncated CSV and in practice skips nothing."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/stress-curve.md#L148-L211" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:12:09Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:38Z" }
---
- proven-by: [check](../fonte/conferencia.md)

What `StopRule` (`relativist-core/src/bench/stop_rule.rs`) recognises:

- `MemoryExceeded`: `vmrss_peak_fraction_of_total` > 0.80.
- `Oom`: the child exited by `SIGKILL` (Linux), 137 (bash 128+SIGKILL) or `0xC0000017` STATUS_NO_MEMORY (Windows); the exit codes are listed as `OOM_EXIT_CODES` in the same file.
- `WallTimeExceeded`: over the per-env budget. Means either a real scaling wall or background load corrupting timing. It is checked after the run ends; it does not kill the run.

By design, a stop emits a sentinel row and larger N for that (workload, env, W) are not run. That holds only inside one `run_one_sequence` call given several N, and there the reason goes on the last row of the N that tripped, not on a separate row.

The canonical campaign does not stop: `stress_curve.sh` starts a separate child for each N and rep (`--n-seq "$N"`) and never reads `stop_reason`, so larger N still run after `MemoryExceeded` or any other stop. If a child exits non-zero, the script at most prints a warning and goes on. The Docker arm does not use StopRule or its 7m30s budget; it drops the rest of the N sweep for a (workload, W) after 3 consecutive failures.

Resume with `reproduce_article/scripts/stress_curve.sh --resume --output-dir <existing>`. It is meant to skip the (workload, env, W, N, rep) tuples already in `raw/in_process.csv`, but each child runs with `--reps 1` and writes `repetition` 0, while the script looks for reps 1 to 5. No tuple matches, so completed reps run again and their rows are appended as duplicates, even though the script prints a count of skipped tuples.

There is no check for a truncated mid-row CSV, although TASK-0704 required refusing it with exit 1. Before resuming, `tail` the file and remove any partial row by hand.
