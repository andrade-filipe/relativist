---
id: decision/compact-portref-not-built
type: decision
title: "Bit-packed PortRef and Agent: not built"
aliases: [SPEC-23/R1, SPEC-23/R2, SPEC-23/R3, SPEC-23/R4, SPEC-23/R5, SPEC-23/R6, SPEC-23/R7, SPEC-23/R8, SPEC-23/R9, SPEC-23/R10, SPEC-23/R11, SPEC-23/R12, SPEC-23/R13, SPEC-23/R14, SPEC-23/R15, SPEC-23/R16, SPEC-23/R17, SPEC-23/R18, SPEC-23/R19, SPEC-23/R20, SPEC-23/R21, SPEC-23/R22, SPEC-23/R23, SPEC-23/R24, SPEC-23/R25, SPEC-23/R26, SPEC-23/R27]
modules: [relativist-core/src/net/types.rs]
verified_by: []
depends_on: [contract/net-types, decision/flat-port-array-storage]
status: current
---

**State.** Not built: `PortRef` is still an enum and `Agent` a struct. Only the *wire* encoding of `PortRef` is compact, by a custom
serializer (a tag byte, one byte for `DISCONNECTED`).

**Context.** The port array is the largest part of a net: 8 bytes per port, 24 of about 40 bytes per live agent. The aim was that
memory, better cache locality and cheaper serialization, with no change to the public API or any invariant.

**Options.** Keep the enum; pack a port into a `u32` (2 tag bits for principal, left, right or free, so ids up to
1,073,741,823, and a larger id must panic with a clear message) and an agent into a `u64`, estimated at 40% less memory per live agent (40 to 24 bytes, all of it from the ports); or go
further to HVM2's two-buffer layout, rejected as too deep a change. The tag has no spare value: new agent symbols could not be
encoded in it.

**Outcome of the design.** Pack, in two steps: first move every pattern match (about 225 sites) behind accessors with no change
of representation, then swap the representation, so a failure is debugged against the known enum. `DISCONNECTED` would become
the largest free-port index. Shrinking `Option<Agent>` through a niche stayed open: it needs id 0 reserved. Worth revisiting
only if memory per agent becomes the limit; the saving was estimated, never measured.

gap: nothing to test until it is built.
