---
type: decision
description: "Planned observability: keep tracing and prometheus-client, adopt OpenTelemetry with a one-container otel-lgtm backend and Claude Code's export; defer Pyroscope."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L563-L599" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Tool | Use | License | Where / wave | Status |
|---|---|---|---|---|
| `tracing` + `tracing-subscriber` | structured logs, spans | MIT | product, W0/W4 | keep (fix filter) |
| `prometheus-client` | the 10 coordinator metrics on `/metrics` | Apache-2.0/MIT | product, W4 | keep (wire it) |
| OpenTelemetry SDK + `opentelemetry-otlp` + `tracing-opentelemetry` | coordinator ↔ worker traces | Apache-2.0 | feature `otel`, W4 | adopt |
| `grafana/otel-lgtm` | traces, metrics, logs, profiles in one container | Apache-2.0 (components AGPL) | laptop, compose profile `obs`, W4 | adopt |
| Claude Code OpenTelemetry export | agents' cost, tokens, tool failures | Anthropic | user-level env, W4 | adopt (B1) |
| Pyroscope | on-demand profiling | Apache-2.0 / AGPL server | laptop | deferred |
