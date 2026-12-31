---
type: rule
description: "SPEC-10 requires TLS behind the `tls` cargo feature, TLS 1.3 only and server-side only (no mTLS in v1), applied to TcpTransport only."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L81-L159" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T18:39:00Z" }
---
What SPEC-10 (R20-R28a) requires, with the types that hold the configuration:

- Feature `tls`: without it there is no `rustls` dependency (`security::tls` is `#[cfg(feature = "tls")]`).
- `rustls` (pure Rust), with `tokio-rustls` in the transport (it enters `Cargo.toml` with that code, #56), **TLS 1.3 only** (`with_protocol_versions(&[&rustls::version::TLS13])`), no 1.2 fallback.
- **Server TLS only** in v1: the coordinator must present a cert and workers must verify it; no mTLS (`with_no_client_auth()`).
- Coordinator: `TlsServerConfig::from_pem_files(cert, key)` loads a PEM cert and private key. The files must come from `--tls-cert` and `--tls-key`, and giving only one must be a configuration error (R25).
- Worker: `TlsClientConfig::from_ca_pem(ca)` loads the CA. When `--tls-ca` is given, the worker must initiate a TLS handshake on connecting (R26). Self-signed CAs must be supported; no external PKI (R27).
- TLS must wrap the existing framing at the TCP-stream level; framing, serialization and transport interface must not change (R24). The handshake must happen after the TCP connection and before any wire message (R28). It applies to `TcpTransport` only, not `ChannelTransport` (R28a).
