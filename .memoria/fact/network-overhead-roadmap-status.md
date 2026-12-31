---
type: fact
description: "c_o/c_r = 2.20 is ~80 % distribution and ~20 % transport; TCP tuning and Unix sockets are done, but the delta protocol is not wired over the network: the coordinator still sends full partitions."
sources: [{ resource: "90037db:docs/roadmap.md#L126-L163" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:16:27Z" }
---
Empirical c_o/c_r = 2.20 (item 2.40 Phase 1+2 calibration). Items 2.22-2.25 attack transport; 2.26 attacks distribution structurally.

- **2.22 TCP tuning, done (SPEC-17 transport abstraction):** `TransportConfig { send_buffer_bytes, recv_buffer_bytes, keepalive, nodelay }` in `relativist-core/src/protocol/tcp.rs`, applied via `socket2::SockRef`; tests `test_buffer_sizes_applied`, `test_keepalive_applied`, `test_tcp_nodelay_applied`. The kernel may cap `SO_SNDBUF/RCVBUF` at `net.core.{wmem,rmem}_max` (admin policy; details via `cargo test test_buffer_sizes_applied`).
- **2.25 same-host fast path, done for Unix:** `UnixTransport`, one of three SPEC-17 transports (TCP, Unix, Channel); tests `protocol::unix::tests` are cfg(unix) only (no native UDS on Windows). Shared memory not shipped.
- **2.26 delta-only protocol (D-005 / SPEC-19), enabled by confluence, marked DONE in the roadmap but not wired over the network:** the design is that workers keep partition state and the coordinator sends only border deltas (`PendingCommutation`, etc.).
  - What exists: the wire messages `InitialPartition`, `RoundStart` and `FinalStateRequest`, the worker-side handlers, and the grid loop `run_grid_delta`.
  - What is missing: no production code sends those messages, and `protocol/coordinator.rs` has no delta path. `run_grid_delta` needs a `WorkerDispatch`, and only tests implement one; `LocalDeltaDispatch` is such a test struct (`merge/grid_delta_integration_tests.rs:58`), not a wire message.
  - On the CLI: `local --delta-mode` is refused (`commands.rs:47`, until "TCP-backed WorkerDispatch ships"); `coordinator --delta-mode` is accepted, but the networked coordinator does not read it.
  - The roadmap records a PROTOCOL_VERSION bump 2→3, and a ~30 % byte reduction per round vs v1 on `ep_annihilation_con 500k w=1`. It says this closes the 2.40 break-even strategy "Delta partition 90% / Stateful workers", but that the full c_o/c_r reduction needs a real LAN, where scarce bandwidth makes the saving outweigh CPU framing cost. With the delta path unwired, today's networked runs do not get a delta saving.
