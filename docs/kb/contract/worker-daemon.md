---
id: contract/worker-daemon
type: contract
title: "Daemon worker: one process, many jobs"
aliases: [SPEC-16/R1, SPEC-16/R2, SPEC-16/R3, SPEC-16/R4, SPEC-16/R5, SPEC-16/R6, SPEC-16/R7, SPEC-16/R8, SPEC-16/R9, SPEC-16/R10, SPEC-16/R11, SPEC-16/R12, SPEC-16/R13]
modules: [relativist-core/src/protocol/worker.rs, relativist-core/src/commands.rs]
verified_by:
  - relativist-core/src/config.rs::test_parse_worker_daemon
  - relativist-core/src/protocol/worker.rs::test_daemon_two_sequential_jobs
  - relativist-core/src/protocol/worker.rs::test_connect_with_retry_infinite_succeeds
  - relativist-core/src/protocol/worker.rs::test_connect_with_retry_max_one
depends_on: [concept/grid-cycle]
status: current
---

Without `--daemon` a worker does one job and exits, after at most 10 connection attempts. With it, the worker loops, so that a long
benchmark campaign does not need a manual restart per run.

- Connection attempts are unlimited, with backoff 1, 2, 4, 8, then 16 s.
- It waits **2 s** after a successful job (the old coordinator needs time to go away) and **5 s** after a failed one. Neither is
  configurable (flags nobody would tune); there is no idle timeout (deferred: operators stop workers by hand). Each job is logged
  with its number and outcome.
- Every failure is retried, including a wrong token or a protocol version mismatch: watch the log.
- Only Ctrl+C is handled. SIGTERM takes the operating system's default. A reduction in progress is not interrupted by Ctrl+C,
  because it runs on the async task that listens for the signal.

The coordinator knows nothing of daemons and no message was added: `Shutdown` means "this job is over". Rejected: coordinator-side
sessions (state across runs for no gain) and a shell loop or process manager (restarts from nothing, adds something else to
install on each machine, and kills a job abruptly; the daemon's intended advantage there is not realised, see above).

```text
relativist worker -c 10.0.0.1:9000 --daemon
```

gap: no test runs the daemon loop itself (the two-jobs test calls the single-job function twice), its signal handling or the delays.
