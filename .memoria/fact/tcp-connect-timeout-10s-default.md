---
type: fact
description: "`TcpTransport::connect` is bounded by `connect_timeout` (default 10 s); on 2026-12-17 it had none, so an unreachable coordinator blocked a worker ~2 min per attempt and one test took 133 s on WSL2."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L64-L92" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:31Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

On 2026-12-17 `protocol::worker::tests::test_connect_with_retry_max_one` took 133 s locally. It connects to `127.0.0.1:1`; under WSL2 mirrored networking a closed loopback port drops instead of refusing, so connect waited for the kernel SYN timeout (~127 s, `tcp_syn_retries=6`). Likely instant on GitHub runners.

The real product gap was in `protocol/tcp.rs:125`: no connect timeout. It is fixed: `TcpTransport::connect` now wraps `TcpStream::connect` in `tokio::time::timeout` with `TransportConfig::connect_timeout` (default 10 s) and returns `ProtocolError::Timeout` when it elapses. The test sets a 500 ms `connect_timeout`.
