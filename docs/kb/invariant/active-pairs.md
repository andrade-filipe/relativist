---
id: invariant/active-pairs
type: invariant
title: Interaction only through principal ports; active pairs are disjoint
aliases: [SPEC-01/T2, SPEC-01/T3]
modules: [relativist-core/src/net/core.rs, relativist-core/src/reduction/]
verified_by:
  - relativist-core/src/net/core.rs::test_connect_principal_enqueues_redex
  - relativist-core/src/net/core.rs::test_connect_principal_auxiliary_no_redex
  - relativist-core/src/net/core.rs::test_connect_auxiliary_auxiliary_no_redex
  - relativist-core/src/reduction/rules.rs::test_interact_comm_internal_wires_no_redex
depends_on: [invariant/port-linearity]
status: current
---

**Statement.** (T2) `(a, b)` is an active pair if and only if the principal ports of `a` and `b` are connected to each
other; principal-auxiliary or auxiliary-auxiliary wires never form one. (T3) Two distinct active pairs share no
agent: an agent has one principal port, and by [[invariant/port-linearity]] it is wired to at most one other port.

**Why it matters.** T2 is locality: a rule only ever touches the two agents of its pair and their direct neighbours.
T3 lets pairs be reduced in any order, or in parallel, without two rules consuming the same agent, and is why in-place
mutation is safe ([[decision/in-place-mutation]]). Violating T2 reduces false redexes; violating T3 breaks confluence.

**How it is checked.** T2 by construction in `connect` (redex only when both ends are `AgentPort(_, 0)`) and the
unit tests above. T3 follows from T1 and is not checked separately.

gap: no test asserts that no `AgentId` appears in two *valid* queued pairs (T3); it is covered only through T1.
