---
id: decision/tcp-session-shape
type: decision
title: Persistent connections, no acknowledgements, concurrent send
aliases: [SPEC-06/R16, SPEC-06/R19, SPEC-06/R21, SPEC-06/R22, SPEC-06/R32]
modules: [relativist-core/src/protocol/coordinator.rs, relativist-core/src/protocol/worker.rs]
verified_by: []
depends_on: [concept/grid-cycle]
status: current
---

**Context.** A run has many rounds, each one a barrier, on a network assumed not to fail (fault tolerance was out of scope).

**Options.** A connection per round, or one per worker for the whole run. An acknowledgement per message, or none. Sending
partitions one by one, or all at once. Ending with an empty message, as the prototype did, or a typed one.

**Outcome.**
- One TCP connection per worker, open until `Shutdown` or a fatal error. Reconnecting each round would pay a handshake and the
  retry logic every time.
- No ACKs. The exchange is strictly request then reply, and TCP already orders and delivers; an ACK adds a round trip and
  says nothing new. Fault tolerance would reopen this.
- Send concurrently: sent in sequence, the last worker would start after all the others had received. Collecting in sequence
  costs little, since the barrier waits for the slowest anyway.
- `Shutdown` is a variant: an empty payload as end signal relies on decoding failing the right way.
