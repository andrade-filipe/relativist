---
type: fact
description: "OpenTelemetry export is spec-defined only: nothing is exported, and the `otel` feature left `Cargo.toml` on 2026-12-31 (#56) because it had no code; it comes back with the export."
sources: [{ resource: "docs/specs/SPEC-11-observability.md" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T18:39:00Z" }
---
Intent (SPEC-11 §3.4): bridge `tracing` spans to OpenTelemetry and export **OTLP over HTTP** (not gRPC) to `OTEL_EXPORTER_OTLP_ENDPOINT` (default `http://localhost:4318`), with `service.name` (`relativist-coordinator`/`-worker`/`-local`), `service.version`, `host.name`. OTel is for traces only; all metrics go through `prometheus-client`.

Since #56 there is no `otel` feature, no OpenTelemetry crate and no `otel_enabled` log field: `--features otel` is an error. Whoever builds the export adds the feature, the crates and the layer in the same change.
