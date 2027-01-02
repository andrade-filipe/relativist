---
id: invariant/reference-validity
type: invariant
title: Reference validity
aliases: [SPEC-01/I2, SPEC-02/R19]
modules: [relativist-core/src/net/debug.rs, relativist-core/src/reduction/rules.rs]
verified_by:
  - relativist-core/src/reduction/rules.rs::test_interact_anni_con_con_self_referencing
  - relativist-core/src/reduction/rules.rs::test_interact_anni_dup_dup_self_referencing
  - relativist-core/src/reduction/rules.rs::test_link_both_endpoints_removed
  - relativist-core/src/reduction/engine.rs::test_reduce_all_con_dup
depends_on: [invariant/port-linearity]
status: current
---

**Statement.** Every `AgentPort(id, p)` stored in the port array names an existing agent (`agents[id]` is `Some`) with
`p <= arity(symbol)`. `FreePort` targets are always acceptable here (they are the partition boundary).

**Why it matters.** A reference to a removed agent is a ghost wire: the next rule would read or rewire a slot that
belongs to nobody (or, with id recycling, to a different agent). The classic way to break it is reconnecting a saved
`PortRef` after both agents of an annihilation were removed. The rules find the other end of such a wire first, and the
`link` guard is the last defense ([[contract/interaction-rules]]).

**How it is checked.** `Net::assert_refs_valid` in debug builds, run by `assert_all_invariants` after each reduction step;
the self-reference tests check there are no ghost slots after annihilation. The old spec also required queued pairs
to name existing agents; that was relaxed on purpose, because queued pairs may be stale ([[invariant/redex-queue-validity]]).

gap: no negative test proves `assert_refs_valid` panics on a dangling reference or an out-of-arity port index.
