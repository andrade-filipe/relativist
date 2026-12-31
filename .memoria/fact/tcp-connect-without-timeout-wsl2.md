---
type: fact
description: "TcpTransport::connect had no timeout (plan of 2026-12-17): on WSL2 mirrored networking 127.0.0.1:1 hangs ~127 s, making one retry test take 133 s."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L130-L216" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

On WSL2 mirrored networking, `127.0.0.1:1` hangs ~127 s on SYN retries, while a GitHub runner is expected to refuse it at once. Either way the code lacked a timeout. `test_connect_with_retry_max_one` took 133 s locally; the lib test step baseline was 174 s.

This is the state when the W0 plan was written; check `protocol/tcp.rs` for whether the fix has landed.
