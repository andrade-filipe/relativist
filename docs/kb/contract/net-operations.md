---
id: contract/net-operations
type: contract
title: Net mutation and lookup operations
aliases: [SPEC-02/R11, SPEC-02/R12, SPEC-02/R13, SPEC-02/R14, SPEC-02/R15a, SPEC-02/R15b, SPEC-02/R16a, SPEC-02/R16b]
modules: [relativist-core/src/net/core.rs]
verified_by:
  - relativist-core/src/net/core.rs::test_connect_bidirectional
  - relativist-core/src/net/core.rs::test_connect_principal_auxiliary_no_redex
  - relativist-core/src/net/core.rs::test_connect_self_loop_panics
  - relativist-core/src/net/core.rs::test_disconnect_both_sides
  - relativist-core/src/net/core.rs::test_remove_agent_already_removed
  - relativist-core/src/net/core.rs::remove_agent_pushes_id_to_free_list
  - relativist-core/src/net/core.rs::removing_an_agent_keeps_the_links_between_free_ports
  - relativist-core/src/net/core.rs::create_agent_recycle_re_initializes_port_slots
  - relativist-core/src/net/core.rs::test_get_target_out_of_bounds
  - relativist-core/src/net/core.rs::test_get_target_freeport
  - relativist-core/src/net/core.rs::test_set_port_out_of_bounds_noop
  - relativist-core/src/net/core.rs::test_get_agent_out_of_range
  - relativist-core/src/net/core.rs::test_get_agent_mut_out_of_range
  - relativist-core/src/net/core.rs::test_count_live_agents_after_removal
  - relativist-core/src/net/core.rs::test_live_agents_iterator
depends_on: [concept/net-model, concept/agent-id-allocation, concept/redex-queue, concept/freeport-and-border]
status: current
---

All mutation goes through four operations; everything is O(1) (amortized for `create_agent`, which may grow the vectors).

- **`create_agent(symbol) -> AgentId`**: pops the free list when allowed, otherwise allocates `next_id`
  (rules in [[concept/agent-id-allocation]]). The arena and port array grow only on the fresh path. Postcondition:
  `agents[id] == Some(Agent { symbol, id })`, all three port slots `DISCONNECTED`.
- **`connect(a, b)`**: writes both directions. Both ends `AgentPort(_, 0)` pushes a redex. Connecting two
  *different* ports of one agent is valid (needed by Church(0)); connecting a port to itself is rejected by a
  debug assertion ([[invariant/port-linearity]]). `FreePort` ends are one-sided ([[concept/freeport-and-border]]).
- **`disconnect(port)`**: sets the port and its peer to `DISCONNECTED`; a no-op on an already disconnected
  port; never touches the redex queue or any external border map (stale entries are by design).
- **`remove_agent(id)`**: disconnects all ports, sets the slot to `None`, and pushes `id` on the free list
  unless it is a protected tombstone. Removing an absent or out-of-range id is a no-op. It leaves
  `freeport_redirects` alone: its keys are `FreePort` ids, not agent ids.
- **`get_target(port) -> PortRef`** reads the peer in O(1). `AgentPort` out of range (index past the port array, e.g. an id never
  created) returns `DISCONNECTED`, it does not panic; `FreePort(_)` always returns `DISCONNECTED` (no slot; the reverse of a border
  wire lives in the border map). It does not check that the agent is live: a freed id's slots read as `DISCONNECTED` only because
  removal cleared them.
- **`set_port` is private** on purpose: it writes one direction only, so callers must use `connect`/`disconnect` to keep the array
  symmetric. Given a `FreePort` as the *port* to write, it does nothing (no slot), and given an out-of-range index it silently does nothing (no growth, no panic).
- **Lookup**: `get_agent` / `get_agent_mut` return `None` for out-of-range or empty slots and are the
  canonical accessors (do not index `agents` directly for reads). `count_live_agents` is O(arena size);
  `live_agents` skips `None` slots.

```text
let a = net.create_agent(Con); let b = net.create_agent(Con);
net.connect(AgentPort(a,0), AgentPort(b,0));   // redex_queue == [(a, b)]
```
