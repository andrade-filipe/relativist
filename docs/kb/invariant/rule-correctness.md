---
id: invariant/rule-correctness
type: invariant
title: Each rule has Lafont's topology and preserves the net invariants
aliases: [SPEC-01/T5, SPEC-03/R2, SPEC-03/R3, SPEC-03/R4, SPEC-03/R5, SPEC-03/R7]
modules: [relativist-core/src/reduction/rules.rs]
verified_by:
  - relativist-core/src/reduction/rules.rs::test_interact_anni_con_con_cross
  - relativist-core/src/reduction/rules.rs::test_interact_anni_dup_dup_parallel
  - relativist-core/src/reduction/rules.rs::test_interact_void_removes_both_agents
  - relativist-core/src/reduction/rules.rs::test_interact_comm_external_wires
  - relativist-core/src/reduction/rules.rs::test_interact_comm_internal_wires
  - relativist-core/src/reduction/rules.rs::test_interact_eras_con_era
  - relativist-core/src/reduction/rules.rs::test_interact_eras_dup_era
  - relativist-core/src/reduction/rules.rs::test_interact_comm_new_agent_symbols
  - relativist-core/src/reduction/rules.rs::test_interact_eras_agent_balance
depends_on: [contract/interaction-rules, invariant/port-linearity, invariant/reference-validity, invariant/agent-id-uniqueness]
status: current
---

**Statement.** Each of the six rules produces exactly the right-hand side of Lafont's Fig. 2 (the table in
[[contract/interaction-rules]]), and applying a rule leaves [[invariant/port-linearity]] (T1, I1),
[[invariant/reference-validity]] (I2) and [[invariant/agent-id-uniqueness]] (I3') intact.

**Why it matters.** A wrong topology does not crash; it silently computes a different function, and confluence
([[invariant/strong-confluence]]) is only a theorem about the *correct* rules. The easy mistakes: swapping cross and parallel
in annihilation, or crossing the wrong aux ports in commutation. Rule code must also never assert that ids returned by
consecutive `create_agent` calls increase (recycling makes that false).

**How it is checked.** One unit test per rule on a net with context neighbours (agents created and destroyed,
reconnection topology, new-redex detection, other agents untouched), and in debug builds `assert_all_invariants()` after every
step of every reduction test.

gap: the rule tests assert topology on small nets; there is no oracle comparing rule output to an independent
implementation (the Haskell prototype) on random nets.
