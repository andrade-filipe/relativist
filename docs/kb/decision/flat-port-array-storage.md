---
id: decision/flat-port-array-storage
type: decision
title: Dense agent arena, flat port array and an enum PortRef
aliases: []
modules: [relativist-core/src/net/]
verified_by: []
depends_on: [concept/net-model]
status: current
---

**Context.** The Haskell prototype kept agents in a `Map` and wires in a list; finding a port's neighbour scanned all wires
(O(w)), which dominated reduction time. HVM2 uses an arena with a compact tagged `u32` port word.

**Options.** (1) `HashMap<AgentId, Agent>`: no wasted slots, but hashing, cache misses and non-deterministic iteration.
(2) Two HVM2-style buffers (`node[]` plus `vars[]`) with a packed `u32` port: least memory (ERA takes no node slot), but two
address spaces, tag bit-twiddling and harder serialization. (3) Dense `Vec<Option<Agent>>` plus one flat
`Vec<PortRef>` at `id * 3 + p`, with `PortRef` as a Rust enum.

**Outcome.** Option 3. O(1) lookup everywhere, trivial indexing and serialization, type-safe pattern matching, readable
`{:?}` output; the prices are 3 slots per ERA and about 6 bytes per `PortRef` instead of 4. Chosen for clarity over
micro-optimization. A packed `u32` newtype around `PortRef` is the migration path if benchmarks show memory or cache
pressure, and it can be done without changing the public API. IDs being dense (recycled, not sparse) is what makes the arena
viable.
