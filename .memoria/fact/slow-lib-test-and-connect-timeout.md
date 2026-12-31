---
type: fact
description: "`TcpTransport::connect` is bounded by `connect_timeout` (default 10 s) since #39; before that, in the 2026-12-17 baseline, one lib test took 133 s of the 137 s run (Q0)."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L278-L297" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:16Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:19Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Lane: agent. Q0 was planned on 2026-12-17 and is done on `develop` (#39).

**Baseline, 2026-12-17:** one lib test, `test_connect_with_retry_max_one`, took 133 s of the 137 s run locally. The real gap behind it was that `TcpTransport::connect` had no connect timeout.

**The plan:**
- Before changing anything, check the 133 s test on a GitHub runner: one `workflow_dispatch` run with `--nocapture` timing.
- Then fix the gap test-first: a connect timeout in `TcpTransport::connect`, proven by a test that connects to a blackholed address and must fail within the timeout.
- Done: the slow test takes under 2 s locally too, and the new test proves the timeout.
- Switching to nextest does not speed the suite up (139 s vs 137 s); Q0 does.

**In place now:**
- `TcpTransport::connect` (`relativist-core/src/protocol/tcp.rs`) wraps `TcpStream::connect` in `tokio::time::timeout` with `TransportConfig::connect_timeout`, default 10 s, and returns `ProtocolError::Timeout` when it fires.
- `test_connect_times_out_on_blackhole` proves it against an unroutable address (`192.0.2.1:9`).
- The formerly slow test now sets a 500 ms `connect_timeout`.
