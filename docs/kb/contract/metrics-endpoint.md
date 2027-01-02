---
id: contract/metrics-endpoint
type: contract
title: The coordinator's /health, /ready and /metrics
aliases: [SPEC-11/R10, SPEC-11/R12, SPEC-11/R14, SPEC-11/R15, SPEC-11/R16, SPEC-11/R17, SPEC-11/R19, SPEC-11/R20, SPEC-11/R21, SPEC-11/R22, SPEC-11/R22a, SPEC-11/R24, SPEC-11/R24a, SPEC-11/T5, SPEC-11/T6, SPEC-11/T7, SPEC-11/T8, SPEC-11/T8a]
modules: [relativist-core/src/observability/http.rs, relativist-core/src/observability/metrics.rs, relativist-core/src/protocol/coordinator.rs]
verified_by:
  - relativist-core/src/observability/http.rs::test_health_endpoint
  - relativist-core/src/observability/http.rs::test_ready_not_ready
  - relativist-core/src/observability/http.rs::test_ready_when_ready
  - relativist-core/src/observability/http.rs::test_metrics_endpoint
  - relativist-core/src/observability/metrics.rs::test_register_metrics
  - relativist-core/src/protocol/coordinator.rs::test_metrics_port_serves_while_the_coordinator_runs
  - relativist-core/src/protocol/coordinator.rs::test_metrics_port_series_agree_with_grid_metrics
depends_on: [contract/grid-metrics, decision/observability-backends]
status: current
---

Only with the `metrics` feature **and** `--metrics-port <port>`: without the flag no port opens (the design had 9090 by default). It
listens on the `--bind` address, for the duration of the run, and is bound before waiting for workers so a busy port fails early.

- `GET /health` 200 `ok`: the process answers.
- `GET /ready` 503 until the coordinator listens for workers, then 200; 503 again if the run fails, but the server
  stops at once after that, so a probe may find the port closed. An explicit flag (`is_ready`),
  not a comparison on the order of the states, which would break silently when someone adds or reorders a state.
- `GET /metrics` OpenMetrics text (`application/openmetrics-text; version=1.0.0`), updated at the end of each round.

Series, all prefixed `relativist_`: rounds, active workers, partitions dispatched, border redexes (last round), dispatch and return
bytes, interactions by `rule`, and round, split and merge duration histograms with buckets 0.001, 0.005, 0.01, 0.05, 0.1, 0.5, 1, 5,
30 s, because web-latency defaults do not fit rounds from under a millisecond to tens of seconds. Label values must stay bounded:
`rule` yes, round or partition index never. Workers have no HTTP server; their numbers reach the coordinator in their results.
Per-message-type counters and heartbeat latency were designed and not built.

```text
relativist coordinator -w 2 -i net.bin --metrics-port 9090 &
curl -s --retry 20 --retry-delay 1 --retry-connrefused localhost:9090/metrics   # the port opens after the input loads, closes with the run
```
