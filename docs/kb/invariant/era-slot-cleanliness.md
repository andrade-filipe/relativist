---
id: invariant/era-slot-cleanliness
type: invariant
title: ERA auxiliary slots stay DISCONNECTED
aliases: [SPEC-01/I6]
modules: [relativist-core/src/net/debug.rs, relativist-core/src/net/core.rs]
verified_by:
  - relativist-core/src/net/debug.rs::test_era_dirty_auxiliary_panics
  - relativist-core/src/net/core.rs::test_create_agent_era_uniform_slots
  - relativist-core/src/reduction/rules.rs::test_interact_eras_era_slots_clean
depends_on: [concept/net-model, invariant/port-linearity]
status: current
---

**Statement.** For every ERA agent, port slots 1 and 2 hold `DISCONNECTED`, and no slot of the port array refers to
`AgentPort(era, 1)` or `AgentPort(era, 2)`.

**Why it matters.** T1/I1 only iterate `0..=arity`, which for ERA is port 0 alone, so slots 1 and 2 are outside their
reach. A stray `PortRef` there is a phantom connection invisible to every other assertion that can corrupt a net during
merge or split. The parser and text validators must not apply T1 to those slots either; they are unused by design.

**How it is checked.** `assert_era_unused_ports_clean` (debug, in `assert_all_invariants`). The "nothing refers to an
ERA aux port" half is not checked by the code.

gap: the reverse-reference half (no port holds `AgentPort(era, 1|2)`) has no assertion and no test.
