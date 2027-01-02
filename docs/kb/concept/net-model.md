---
id: concept/net-model
type: concept
title: The Net data model
aliases: [SPEC-02/R6, SPEC-02/R7, SPEC-02/R8, SPEC-02/R22, SPEC-00/net-structures]
modules: [relativist-core/src/net/]
verified_by: []
depends_on: [contract/net-types, decision/flat-port-array-storage]
status: current
---

A `Net` is the concrete form of the formal pair (A, W): agents A live in a dense arena
(`agents: Vec<Option<Agent>>`, index = `AgentId`, `None` = free slot) and the wires W are implicit in a flat
port array (`ports: Vec<PortRef>`, port `(id, p)` at index `id * 3 + p`, each slot holding the peer
port). Operational state rides along: `redex_queue`, `next_id`, `free_list`, `root`, plus partition-only
fields that are not serialized. Wires are never stored as pairs; the array is symmetric by construction
([[invariant/port-linearity]]).

Things the type alone does not tell you:

- **Uniform 3 slots per agent**, ERA included. ERA wastes 2 slots (about 33% overhead at 50% ERAs); this
  was a deliberate trade for trivial indexing. Variable-arity layout is a post-v1 option if benchmarks ask.
  The unused slots must stay clean ([[invariant/era-slot-cleanliness]]).
- **`DISCONNECTED` is `FreePort(u32::MAX)`**, a sentinel, not a real free port. It is transient during a rule
  and permanent only for unused ERA slots and the root's principal port ([[invariant/root-port-consistency]]).
  Receivers of serialized nets must not treat it as a valid free port id.
- **The arena is never compacted.** Removed agents leave `None` slots, recycled through the free list
  ([[concept/agent-id-allocation]]). Compaction with id remapping, between grid rounds, is a possible future
  optimization, not a requirement.
- **Mutation goes through `create_agent`, `connect`, `disconnect`, `remove_agent`** ([[contract/net-operations]]);
  writing `agents` or `ports` directly bypasses the invariants.
- Border wires (one end `FreePort`) are the one place the symmetry is relaxed:
  [[concept/freeport-and-border]].
