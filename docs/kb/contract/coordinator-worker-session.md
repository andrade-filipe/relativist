---
id: contract/coordinator-worker-session
type: contract
title: A TCP run - registration, rounds, timeouts and failure
aliases: [SPEC-06/R2a, SPEC-06/R17, SPEC-06/R18, SPEC-06/R23, SPEC-06/R24, SPEC-06/R25, SPEC-06/R30, SPEC-06/R31, SPEC-06/R36, SPEC-06/R37]
modules: [relativist-core/src/protocol/coordinator.rs, relativist-core/src/protocol/worker.rs, relativist-core/src/protocol/config.rs]
verified_by:
  - relativist-core/src/protocol/coordinator.rs::test_accept_workers_drops_a_silent_connection
  - relativist-core/src/protocol/coordinator.rs::test_accept_workers_survives_connections_that_never_register
  - relativist-core/src/protocol/coordinator.rs::test_accept_workers_timeout
  - relativist-core/src/protocol/worker.rs::test_connect_with_retry_max_one
  - relativist-core/src/protocol/worker.rs::test_retry_continues_after_timeout
  - relativist-core/src/protocol/tcp.rs::test_connect_times_out_on_blackhole
depends_on: [contract/wire-messages, decision/tcp-session-shape]
status: current
---

The coordinator listens (default `127.0.0.1:9000`); workers connect to it.

- **Connect.** A worker retries with backoff 1 s, doubling to 16 s, 10 attempts; in daemon mode, without limit. Each TCP
  attempt is cut at 10 s, or an unreachable address would stall the loop.
- **Register is mandatory**, with or without a token. A connection that stays silent for 30 s, sends something else, has the
  wrong version or token, or leaves before its `RegisterAck` is dropped and the coordinator **keeps waiting**: a stray
  client must not kill the run. An id is consumed only once the ack went out, so worker ids have no gaps.
- The run starts when `--workers` workers are registered (one less with `--hybrid`, where the coordinator is a worker
  itself), or fails after **120 s**.
- **Each round:** all `AssignPartition` are sent concurrently (60 s for the whole batch); results are read one worker after
  another, each with its own **600 s**. The barrier is all of them.
- **Failure aborts the run.** A lost connection, a timeout, a wrong round number or an unexpected message returns an error,
  with no `Shutdown` to the others (they see the connection close). No round is retried. The elastic options that change
  this are another subject and experimental.
- **End.** `Shutdown` to every worker, best effort, outside the round metrics.
- The three round and start-up timeouts have no CLI flag: `docs/adr/0007-no-cli-flags-for-round-timeouts.md`.

gap: no test covers the abort on a lost worker or the per-worker collect timeout in the run loop.
