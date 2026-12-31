---
type: idea
description: "Planned: instrument once with OpenTelemetry into one `grafana/otel-lgtm` container, going from metrics and spans to distributed traces and dashboards; the first slice, the log filter fix (O0), is done."
serve_quando: ["I can't see what a distributed run is doing, or where each superstep's time goes, on a small laptop."]
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L258-L277" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:20:23Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:29Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Observability plan for the running system (design proposal of 2026-12-17).

Backend: `grafana/otel-lgtm` (one container for traces, metrics, logs, profiles; ~2 GB reserved; dev/test grade). OpenTelemetry instrumentation lets the backend change without code changes.

| Slice | Done when | Lane |
|---|---|---|
| O0 (**done**, #36): log filter `relativist::*` → `relativist_core::*` | in place: `DEFAULT_LOG_FILTER` in `relativist-core/src/observability/tracing_init.rs` uses `relativist_core::*` targets, and `test_default_filter_emits_coordinator_info` covers that `coordinator` `info!` is emitted by default | agent |
| O1: close SPEC-11 as written: `CoordinatorMetrics` in the coordinator loop, `--metrics-port`, spans `grid_cycle` > `split` > `dispatch` > `reduce` > `merge`, Docker image with `observability` features | `curl :PORT/metrics` shows `relativist_rounds_total` > 0 after a local grid run; span contract test passes | agent |
| O2: compose profile `obs` with otel-lgtm; measure RAM/CPU (`docker stats`) | profile starts; numbers in `docs/operations/` | agent |
| O3: feature `otel` with `opentelemetry-otlp` + `tracing-opentelemetry` (current stable set), `service.name` per role, trace context from `run_id` first (no wire change), then a reserved frame flag (wire change → SPEC amendment) | one trace shows coordinator and worker spans of the same superstep | approval (wire format) |
| O4: BSP SLIs and dashboards as code (superstep duration by phase, worker imbalance, bytes on wire, interactions/s, net size, failures/retries), 3 alerts max | dashboards provisioned from repo files | agent |
| O5 (deferred, nothing needs it yet): on-demand profiling (pyroscope) | flamegraph for one bench run | agent |
