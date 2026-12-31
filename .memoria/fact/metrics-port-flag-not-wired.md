---
type: fact
description: "`--metrics-port` (SPEC-11 R20) is specified but not wired in `config.rs`; the metrics router and server helper exist and are tested, but the running coordinator does not start them."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L216-L280" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:15:22Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:55Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Behind the `metrics` feature: `observability::http::metrics_router` (axum), run by `spawn_metrics_server` as a background tokio task on its own port (spec default `9090`, separate from the grid protocol port), stopped by a oneshot signal. `--metrics-port` was marked for a later phase. As of 2026-12-26 `spawn_metrics_server` is called only in its test, so the running coordinator does not serve these endpoints.

Routes the router defines:

- `/metrics`: 200, `application/openmetrics-text; version=1.0.0; charset=utf-8`
- `/health`: 200 `ok` (liveness), `text/plain`
- `/ready`: 200 `ready` / 503 `not ready`, `text/plain`

`/ready` reads an `AtomicBool` (`is_ready`). By design (SPEC-11 R22) the coordinator FSM is to set it: false in `Init` or `Error`, true from `WaitingForWorkers` through `Done`. Today only the tests in `observability/http.rs` set it; the FSM does not. A boolean was used to avoid fragile enum-ordinal comparison.
