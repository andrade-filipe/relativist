---
type: guide
description: "Tier 1 is localhost without auth, Tier 2 adds `--token`, Tier 3 (token + TLS 1.3, SPEC-10) is not usable yet: the `--tls-*` flags are refused in every build."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L216-L280" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T18:39:00Z" }
---
```bash
# Tier 1 (dev, localhost, no auth)
relativist coordinator --workers 2 --input net.bin

# Tier 2 (token auth on a private network)
relativist coordinator --workers 4 --bind 0.0.0.0:9000 --token auto --input net.bin
RELATIVIST_TOKEN=<base64> relativist worker --coordinator HOST:9000

# Tier 3 (token + TLS 1.3, SPEC-10): not usable yet. The transport has no TLS, so --tls-cert, --tls-key and --tls-ca are refused.

# JSON logs, more reduction verbosity
RUST_LOG=relativist_core::reduction=trace \
  relativist coordinator --workers 2 --log-format json --input net.bin
```

Metrics endpoints: `cargo build --features metrics` compiles them, and the design is `GET :9090/metrics`, but as of 2026-12-26 nothing outside tests starts the server, so that address is not served.

Features: default = `tracing`, `tracing-subscriber` (structured logs, `fmt::Layer`, `EnvFilter`); `metrics` = `prometheus-client`, `axum`; `tls` = `rustls` (it loads certificates; the TLS 1.3 transport that SPEC-10 requires does not exist yet, so the `--tls-*` flags are refused). OTLP/HTTP trace export is planned in SPEC-11, with no feature for it today.
