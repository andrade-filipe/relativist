---
id: decision/transport-trait
type: decision
title: A Transport trait over byte streams, with TCP and Unix sockets
aliases: [SPEC-17/R1, SPEC-17/R3, SPEC-17/R4, SPEC-17/R5, SPEC-17/R17, SPEC-17/R18, SPEC-17/R19, SPEC-17/R20, SPEC-17/R34, SPEC-17/R37, SPEC-17/R39]
modules: [relativist-core/src/protocol/transport.rs]
verified_by: []
depends_on: [concept/grid-cycle]
status: current
---

**Context.** TCP was hard-coded in the coordinator and the worker. A faster same-host path needs another way to connect, and
tests need none.

**Options.** Only tune the existing sockets; a trait with associated stream types; separate listener and connector traits;
generics over the transport; one object-safe trait returning a boxed stream. Same host: Unix sockets, Windows named pipes,
shared memory.

**Outcome.** One object-safe trait (through `async_trait`: native async traits do not allow `dyn` dispatch) returning a boxed `AsyncRead + AsyncWrite` stream. Framing was
already generic, so it did not change, and a TLS stream fits without touching the trait. One virtual call per read or write is
noise next to the system call. Coordinator and worker go through the trait, not `tokio::net`. The transport carries bytes and
owns no correctness property.

- Unix sockets, not shared memory: shared memory is much more code (ring buffers, wake-ups) for little gain at these frame
  sizes. Published figures put Unix sockets at 2-3 times lower latency than TCP loopback; not measured here. Named pipes
  were deferred.
- **No automatic switch on loopback,** only a suggestion in the log: across containers `127.0.0.1` does not prove a shared filesystem.
- Nagle off: large frames followed by a flush, and the small handshake would wait up to 40 ms.
- 4 MiB buffers: the Linux default (about 208 KB) means thousands of wake-ups per large frame.
- Keepalive 30 s plus 3 probes at 10 s finds a dead peer in about a minute instead of hours, well inside the collect timeout.
