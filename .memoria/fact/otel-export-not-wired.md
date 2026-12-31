---
type: fact
description: "OpenTelemetry export is spec-defined only: the `otel` feature, its dependencies and the `otel_enabled` log field exist, but there is no `OpenTelemetryLayer` and nothing is exported."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L216-L280" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:14Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:55Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Intent (`--features otel`: `opentelemetry`, `opentelemetry_sdk`): bridge `tracing` spans to OpenTelemetry and export **OTLP over HTTP** (not gRPC) to `OTEL_EXPORTER_OTLP_ENDPOINT` (default `http://localhost:4318`), with `service.name` (`relativist-coordinator`/`-worker`/`-local`), `service.version`, `host.name`. OTel is for traces only; all metrics go through `prometheus-client`.

As of 2026-12-24: the feature and deps exist and `init_tracing` reports `otel_enabled`, but no `.rs` file references `opentelemetry` or `OpenTelemetryLayer`, so there is no layer and no export. Building with `--features otel` only adds the dependencies and changes that log field.
