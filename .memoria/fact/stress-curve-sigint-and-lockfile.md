---
type: fact
description: "Ctrl-C on the stress-curve orchestrator exits 130, but its trap signals the rep child only on the first, header-writing rep (later it hits `tail`); `kill -9` bypasses the trap and can leave a stale lock and a dangling child."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/stress-curve.md#L212-L272" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:12:28Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:38Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- A trap on `INT TERM` is meant to forward the signal to the in-flight rep child (`$REP_PID`): it sends SIGTERM, waits up to 10 s, then sends `SIGKILL`.
- In `reproduce_article/scripts/stress_curve.sh` this reaches the rep child only on the first invocation, the one that writes the CSV header. Once `raw/in_process.csv` exists, the child is launched as `relativist ... | tail -n +2 >> csv &`, so `$!` (and `$REP_PID`) is the PID of `tail`. The trap then signals `tail`, and the `relativist` process may keep running: check for it after an abort.
- User abort exits **130** (128 + SIGINT; it was 10 before).
- A PID lockfile at `$OUTPUT_DIR/.lock` blocks concurrent runs. `--resume` refuses if a live PID holds it; a stale lock is claimed with a warning.
- `kill -9` of the orchestrator: clean up the stale lock and the child manually.

Source: TASK-0720 BUG-004.
