---
id: concept/freeport-and-border
type: concept
title: FreePort sentinels, border wires and the one-sided write
aliases: [SPEC-02/R23, SPEC-03/R26]
modules: [relativist-core/src/net/, relativist-core/src/reduction/rules.rs, relativist-core/src/partition/, relativist-core/src/merge/]
verified_by:
  - relativist-core/src/net/core.rs::test_connect_agent_to_freeport
  - relativist-core/src/net/core.rs::test_set_port_freeport_noop
  - relativist-core/src/net/core.rs::test_disconnect_freeport_noop
  - relativist-core/src/reduction/rules.rs::test_link_with_freeport
  - relativist-core/src/reduction/rules.rs::test_interact_anni_with_freeport
  - relativist-core/src/reduction/rules.rs::test_interact_comm_with_freeport
  - relativist-core/src/reduction/rules.rs::test_interact_eras_with_freeport
  - relativist-core/src/merge/grid.rs::test_g1_freeport_redirect_regression
  - relativist-core/src/merge/grid.rs::borders_with_the_number_of_a_removed_agent_are_kept
  - relativist-core/src/merge/grid.rs::new_borders_do_not_take_the_id_of_linked_free_ports
  - relativist-core/src/merge/grid.rs::a_wire_that_crosses_many_borders_is_restored
depends_on: [concept/net-model]
status: current
---

`FreePort(bid)` is one variant with two meanings: a Lafont interface port of the original net, or a synthetic
boundary marker the partitioner inserts where it cuts a wire (carrying a border id for merge). The type
cannot tell them apart; context (the border map in partition/merge) does. A `FreePort` has no slot in the
port array, so a border wire is stored on the `AgentPort` side only:
`connect(AgentPort(42,1), FreePort(7))` writes `ports[42*3+1] = FreePort(7)` and nothing for the reverse.

Consequences a change must respect:

- **Bidirectionality (T1/I1) is relaxed for `FreePort` ends.** The reverse mapping lives in the external
  border map / `free_port_index`, rebuilt by scanning the port array after local reduction (lazy
  reconstruction). The reduction engine deliberately knows nothing about partitioning: rules read and write
  `PortRef`s through `get_target`/`connect`, and a `FreePort` target is just another `PortRef`.
- **`disconnect` does not update external maps.** An entry for a border whose agent port was disconnected
  goes stale on purpose; merge handles missing border entries.
- **`connect` never creates a redex from a `FreePort` end.** Border redexes appear at merge, when sentinels
  resolve to `AgentPort`s.
- **`FreePort`-to-`FreePort` connections would be lost** (no slot on either side), so `connect` records them
  in `freeport_redirects`, by `FreePort` id. Removing an agent must not touch the map, and the ids of new
  borders start after the ones in it, because every partition gets a copy.
- **One wire may cross several borders.** Each reduction that joins two borders makes the wire longer. Merge
  follows it from one end to the other, always leaving a border by the *other* partition; a border number alone
  does not say which way the wire goes on.
- Internal wires (both ends `AgentPort`) versus border wires is the distinction partitioning conditions
  C1-C3 are stated over.
