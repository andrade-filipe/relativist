---
id: concept/observability
type: concept
title: Logs, and where diagnostics go
aliases: [SPEC-07/R35, SPEC-07/R36, SPEC-11/R1, SPEC-11/R2, SPEC-11/R3, SPEC-11/R4, SPEC-11/R5, SPEC-11/R6, SPEC-11/R7, SPEC-11/R8, SPEC-11/R9, SPEC-11/R9a, SPEC-11/R25, SPEC-11/R26, SPEC-11/R28, SPEC-11/R29, SPEC-11/R30, SPEC-11/R33a, SPEC-11/R34, SPEC-11/R35, SPEC-11/R37, SPEC-11/R32, SPEC-11/T2]
modules: [relativist-core/src/observability/, relativist-cli/src/main.rs]
verified_by:
  - relativist-core/src/observability/tracing_init.rs::test_default_filter_emits_coordinator_info
  - relativist-core/src/observability/tracing_init.rs::test_default_filter_targets_this_crate
depends_on: [decision/observability-backends]
status: current
---

`tracing` is the only instrumentation API, so back ends are chosen at startup and not in the code. All logs go to **stderr**: when
they went to stdout they corrupted a benchmark CSV with warning lines. `println!` is for command output only.

- `--log-format text|json` on `coordinator`, `worker`, `local`; the default is text (no terminal detection).
- `RUST_LOG` overrides the defaults; levels are fixed at startup. Hot paths (reduction, net, framing) default to `warn`, lifecycle
  (coordinator, worker, partition, security) to `info`. Targets are `relativist_core::...`.
- Events carry target, thread id and timestamp, no file and line, plus fields such as `worker_id` where the call adds them. Initializing twice panics.
- Levels: `error` unrecoverable, `warn` odd but not fatal, `info` lifecycle, `debug` sizes and timings, `trace` data dumps.
- No rotation, retention, dashboards or alert rules: operators use their own tools.

**Designed, not built:** spans on split, reduce, merge and dispatch, state-transition logging in the running loop, a fixed set of
`error` events (failures mostly surface as the returned error), and all OpenTelemetry export (`otel` was removed with its
dependencies; it returns with the change that adds it: OTLP over HTTP, spans only).
