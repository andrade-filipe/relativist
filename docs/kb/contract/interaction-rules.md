---
id: contract/interaction-rules
type: contract
title: The six interaction rules and the link guard
aliases: [SPEC-03/R10, SPEC-03/R25, SPEC-00/interaction-rules]
modules: [relativist-core/src/reduction/rules.rs]
verified_by:
  - relativist-core/src/reduction/rules.rs::test_interact_anni_con_con_cross
  - relativist-core/src/reduction/rules.rs::test_interact_anni_dup_dup_parallel
  - relativist-core/src/reduction/rules.rs::test_interact_void_removes_both_agents
  - relativist-core/src/reduction/rules.rs::test_interact_comm_external_wires
  - relativist-core/src/reduction/rules.rs::test_interact_comm_internal_wires
  - relativist-core/src/reduction/rules.rs::test_interact_comm_portref_survives_realloc
  - relativist-core/src/reduction/rules.rs::test_interact_eras_con_era
  - relativist-core/src/reduction/rules.rs::test_interact_eras_dup_era
  - relativist-core/src/reduction/rules.rs::test_interact_anni_con_con_self_referencing
  - relativist-core/src/reduction/rules.rs::test_interact_anni_partial_self_reference
  - relativist-core/src/reduction/rules.rs::test_self_loop_con_con_b_has_self_loop
  - relativist-core/src/reduction/rules.rs::test_self_loop_con_con_both_self_loops
  - relativist-core/src/reduction/rules.rs::annihilation_follows_a_wire_inside_the_pair
  - relativist-core/src/reduction/rules.rs::commutation_keeps_a_wire_inside_the_pair
  - relativist-core/src/reduction/rules.rs::commutation_with_a_loop_on_the_dup_crosses_the_new_dups
  - relativist-core/src/reduction/rules.rs::erasure_of_an_agent_with_a_loop_leaves_nothing
depends_on: [contract/rule-dispatch, invariant/rule-correctness, concept/freeport-and-border]
status: current
---

Every rule follows one pattern: **read the neighbours of the auxiliary ports, remove the two agents, create any
new agents, reconnect with `link`**. Reading first matters: the saved `PortRef`s are index-based, so they
survive `Vec` reallocation in `create_agent`. `a`/`b` are the active pair; `a.1`..`b.2` mean the peers of
their auxiliary ports.

| Pair | Result | Agents (destroyed / created) |
|------|--------|------------------------------|
| CON-CON (annihilation, **cross**) | `a.1 - b.2`, `a.2 - b.1` | 2 / 0 |
| DUP-DUP (annihilation, **parallel**) | `a.1 - b.1`, `a.2 - b.2` | 2 / 0 |
| ERA-ERA (void) | nothing | 2 / 0 |
| CON-DUP (commutation) | see below; the only rule that grows the net | 2 / 4 (+2) |
| CON-ERA, DUP-ERA (erasure) | a new ERA on each of `a.1`, `a.2` | 2 / 2 |

The cross-versus-parallel asymmetry is what makes the system universal; swapping them silently breaks every
non-trivial reduction. *Cross* and *parallel* are about port numbers: gamma-gamma is the rule that exchanges the two
ports (Lafont 1997, section 2.1). Do not judge it by a drawing, where the lower agent is turned around, and so are
its ports. **CON-DUP** creates DUPs `p`, `q` and CONs `r`, `s`. External wires: `p.0 - a.1`,
`q.0 - a.2` (old CON side), `r.0 - b.1`, `s.0 - b.2` (old DUP side). Internal wires, crossed:
`p.1 - r.1`, `p.2 - s.1`, `q.1 - r.2`, `q.2 - s.2`. Only external wires can form new redexes (up to 4 for commutation, 2 for annihilation and erasure).

- **A wire between two aux ports of the pair is a wire of the net (R25).** It can join the two agents
  (`a.1 - b.1`) or two ports of one agent (a *self-loop*, as in the Church(0) identity). No case is special.
  Annihilation starts at each neighbour outside the pair and follows inner wires and joins to the neighbour at
  the other end; what closes on itself vanishes. In commutation and erasure, `link_heirs` links the principal
  ports of the two new agents that take the places of the ends, which makes a new redex.
- **The saved targets may name ports of the pair, and a new agent may get the id of a removed one.** Compare a
  target with the old ports before using it as a port of the net; otherwise the wire goes to the wrong agent.
- **`link` is `connect` with a guard.** If either end is an `AgentPort` of an already removed agent, `link` does
  nothing. It protects [[invariant/reference-validity]] as a last defense. It is not the way to handle inner
  wires: up to v0.23.1 the rules relied on it and lost them.
- **`FreePort` neighbours are legal** in partitioned sub-nets; rules treat them like any `PortRef`
  ([[concept/freeport-and-border]]).
- Rule functions assume live, normalized agents ([[contract/rule-dispatch]]); `reduce_step` guarantees it.
