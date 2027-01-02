---
id: contract/run-lifecycle
type: contract
title: What a coordinator and a worker do, and how long they wait
aliases: [SPEC-07/R12, SPEC-07/R13, SPEC-07/R14, SPEC-07/R16, SPEC-07/R17, SPEC-07/R18, SPEC-07/R20]
modules: [relativist-core/src/commands.rs, relativist-core/src/protocol/coordinator.rs, relativist-core/src/protocol/worker.rs, relativist-core/src/protocol/config.rs]
verified_by:
  - relativist-core/src/protocol/coordinator.rs::test_accept_workers_timeout
  - relativist-core/src/protocol/coordinator.rs::test_accept_workers_drops_a_silent_connection
  - relativist-core/src/protocol/coordinator.rs::test_accept_workers_survives_connections_that_never_register
  - relativist-core/src/protocol/worker.rs::test_backoff_sequence
  - relativist-core/src/protocol/worker.rs::test_connect_with_retry_max_one
  - relativist-core/src/commands.rs::a_failed_save_is_reported_after_the_metrics_are_written
  - relativist-core/tests/cli_integration.rs::test_local_mode_nonexistent_file
depends_on: [contract/cli, contract/grid-loop, decision/centralized-merge]
status: current
---

**Coordinator:** load the net (a missing or unreadable file fails before any wait), wait for exactly `--workers` workers, run the
round loop ([[contract/grid-loop]]), tell the workers to shut down, then write `--output` and `--metrics`, print the summary, and only
then report a failed write as an error. **Worker:** connect, register, then reduce each partition it is sent until told to shut down.
`--daemon` makes it reconnect for the next job.

Waiting for all workers is also the start barrier: there is no separate health check of the worker count.

| Limit | Value |
|---|---|
| All workers registered | 120 s |
| A new connection sends its `Register` | 30 s, then it is dropped and the wait goes on |
| Distribute partitions | 60 s |
| Collect results | 600 s |
| Worker connection attempts | 10, backoff 1, 2, 4, 8, 16, 16... s (a daemon retries without limit) |
| Largest frame payload | 1 GiB (the design said 256 MiB) |

The connect, distribute and collect timeouts have no flags; see `docs/adr/0007-no-cli-flags-for-round-timeouts.md`.

`local` runs the same cycle in one process with no sockets: the result must be isomorphic to that of a distributed or a sequential
run, and the network metrics are 0. It reduces the partitions one after another. Running them on threads
(rayon) was decided in the design and never built, so `local` is not a shared-memory parallel baseline.
