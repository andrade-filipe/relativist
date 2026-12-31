---
type: guide
description: "Planned fix (W0 Task 2, branch feature/w0-connect-timeout): TransportConfig.connect_timeout, default 10 s, returning ProtocolError::Timeout with phase \"connect\"."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L130-L216" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Design**
- `relativist-core/src/protocol/config.rs`: `TransportConfig { pub connect_timeout: Duration, .. }`, default `Duration::from_secs(10)`, doc "Upper bound on a single TCP connect attempt. Ignored for non-TCP backends." Existing struct literals end in `..TransportConfig::default()`, so no call site breaks.
- `relativist-core/src/protocol/tcp.rs`: in `TcpTransport::connect`, wrap `TcpStream::connect(self.bind_addr)` in `tokio::time::timeout(self.config.connect_timeout, …)`; on elapse return `ProtocolError::Timeout { phase: "connect", elapsed: self.config.connect_timeout }` and log at `warn` with `addr`. Other errors stay `ProtocolError::ConnectionLost(io_err)`.
- `connect_with_retry` is unchanged (any `Err` is a failed attempt).
- `relativist-core/src/protocol/worker.rs`: `test_connect_with_retry_max_one` builds the transport with `connect_timeout: Duration::from_millis(500)`; it still asserts `ConnectionLost` (the retry wrapper maps every failure to it).

**Measure first (spec Q0):** read `finished in Ns` of the `Test (library)` step in the latest green `ci.yml` run on `develop` (`gh run list -w ci.yml -b develop -s success -L1`, then `gh api repos/andrade-filipe/relativist/actions/jobs/<job>/logs`); record it in the PR body.

**Failing tests first** (failing state = compile error `no field connect_timeout`; run `cargo test -p relativist-core --lib protocol:: -- connect`)
- `tcp.rs`, `test_connect_times_out_on_blackhole`: `192.0.2.1:9` (in `192.0.2.0/24`, TEST-NET-1, RFC 5737: never routed, packets dropped or rejected), timeout 300 ms, outer 5 s guard; errors in < 2 s.
- `tcp.rs`, `test_connect_refused_fails_fast`: bind then drop a `127.0.0.1:0` listener to get a refusing port; timeout 10 s, outer 15 s; `ConnectionLost` or `Timeout` in < 11 s.
- `config.rs`, `test_default_connect_timeout_is_10s`: `assert_eq!(TransportConfig::default().connect_timeout, Duration::from_secs(10))`.
- `worker.rs`, `test_retry_continues_after_timeout`: `connect_with_retry(&mut t, Some(2))` against `192.0.2.1:9` with `connect_timeout = 100 ms`; message says `after 2 attempts`, returns within 100 ms × 2 + INITIAL_DELAY (1 s) + 2 s. `tokio::time::pause()` is not usable with real sockets.

**Verify**
- `cargo test -p relativist-core --lib -- connect --nocapture`
- `cargo test -p relativist-core --lib test_connect_with_retry_max_one -- --exact`, read `finished in`: < 2 s locally (was 133 s)
- `taskset -c 0-3 cargo test --lib`: 1730+ passed, 0 failed; the step should drop ~130 s from the 174 s baseline

**Ship:** `git commit -m "fix(protocol): bound TCP connect with a 10 s timeout"` (only `config.rs`, `tcp.rs`, `worker.rs`); `git push -u origin feature/w0-connect-timeout && gh pr create --base develop --title "fix(protocol): bound TCP connect with a 10 s timeout" --body "<CI timing, local before/after, tests, Showcase/Tracking lines>"`.
