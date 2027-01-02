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
non-trivial reduction. **CON-DUP** creates DUPs `p`, `q` and CONs `r`, `s`. External wires: `p.0 - a.1`,
`q.0 - a.2` (old CON side), `r.0 - b.1`, `s.0 - b.2` (old DUP side). Internal wires, crossed:
`p.1 - r.1`, `p.2 - s.1`, `q.1 - r.2`, `q.2 - s.2`. Only external wires can form new redexes (up to 4 for commutation, 2 for annihilation and erasure).

- **`link` is `connect` with a guard (R25).** If either end is an `AgentPort` of an already removed agent,
  `link` does nothing. This happens when the pair's aux ports are wired to each other: the references saved before the
  removal then point back to the two agents just removed. Without the guard, annihilation writes into their slots, leaving
  ghost entries that violate [[invariant/reference-validity]]. In CON-CON, a partial self-reference (only `a.1 - b.2`) skips just that link.
- **Self-loops are handled beyond the old spec.** A *self-loop* is an agent whose own aux ports are wired
  together (`p1 - p2`), the Church(0) identity. The code special-cases it: in annihilation, if only one agent
  loops, the *other* agent's external ports are linked to each other (a naive guarded link would leave them
  dangling); both loop gives nothing; erasure of a looping agent creates no ERA; commutation with one loop
  leaves two copies of the looping agent (same symbol), each attached to one external peer of the other agent;
  with both loops nothing remains.
- **`FreePort` neighbours are legal** in partitioned sub-nets; rules treat them like any `PortRef`
  ([[concept/freeport-and-border]]).
- Rule functions assume live, normalized agents ([[contract/rule-dispatch]]); `reduce_step` guarantees it.
