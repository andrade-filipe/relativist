---
type: fact
description: "`coordinator --metrics-port` (SPEC-11 R20) serves /health, /ready and /metrics during the run, and the grid loop updates the series of `CoordinatorMetrics`."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L216-L280" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:15:22Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Behind the `metrics` feature: `observability::http::metrics_router` (axum), run by `spawn_metrics_server` as a background tokio task, stopped by a oneshot signal. `coordinator --metrics-port <port>` starts it on the IP of `--bind` (`MetricsEndpoint` in `protocol/coordinator.rs`). Without the flag no port opens, unlike the spec default of `9090`. No authentication. `CoordinatorMetrics` is registered before the server starts. The grid loop updates it after the workers register, at the end of each round and at the end of the run; the series are listed in `docs/operations/security-observability.md`. The message and heartbeat series of SPEC-11 R14 do not exist.

Routes the router defines:

- `/metrics`: 200, `application/openmetrics-text; version=1.0.0; charset=utf-8`
- `/health`: 200 `ok` (liveness), `text/plain`
- `/ready`: 200 `ready` / 503 `not ready`, `text/plain`

`/ready` reads an `AtomicBool` (`is_ready`): false until the coordinator listens for workers, true from then on, false again if the run fails. A boolean was used to avoid fragile enum-ordinal comparison.
