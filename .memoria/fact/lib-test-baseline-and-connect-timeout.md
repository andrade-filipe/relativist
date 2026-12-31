---
type: fact
description: "The `cargo test --lib` baseline was 174 s wall including build (1727 passed, 1 ignored), and a TCP connect timeout, now in place, was expected to cut about 130 s of it."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L331-L341" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:16:11Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:28Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Library test time (December 2026):

- Baseline: 174 s wall including build, 1727 passed, 1 ignored (baseline table in `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md:73`). Target after the W0 connect-timeout fix: about 130 s faster locally, with the step also measured on CI. The W0 plan (`docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md`, "Done for W0") gives this as an exit criterion, not as a measured result.
- Cause of the slow part: `test_connect_with_retry_max_one` took 133 s, because a connect with no timeout hangs on SYN retries (about 127 s to `127.0.0.1:1` on WSL2 mirrored networking). Source: Task 2 (Q0) of the same W0 plan.
- In place now: `TcpTransport::connect` is bounded by `TransportConfig::connect_timeout`, 10 s by default (#39), and that test sets it to 500 ms.
