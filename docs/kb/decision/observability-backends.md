---
id: decision/observability-backends
type: decision
title: tracing, prometheus-client, one scrape target
aliases: [SPEC-11/R11, SPEC-11/R13, SPEC-11/R27, SPEC-11/R36]
modules: [relativist-core/src/observability/]
verified_by: []
depends_on: []
status: current
---

**Context.** An operator needs to follow long runs and get the overhead breakdown without adding weight to the default build.

**Options and outcome.**
- **`tracing`** with composable subscriber layers, not `log` or printing.
- **`prometheus-client`** (official, OpenMetrics) over the legacy `rust-prometheus` or the `metrics` facade; behind a feature, so the
  default build compiles no HTTP server.
- **A separate port** for HTTP: mixing it with the binary protocol makes parsing ambiguous.
- **Workers report through the protocol**, not their own endpoints: no ports or discovery per worker, one thing to scrape.
- **OpenTelemetry for traces only, over HTTP** (designed): gRPC needs a protobuf toolchain, and metrics keep one path.
