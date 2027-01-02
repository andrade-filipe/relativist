---
id: invariant/local-reduction-equivalence
type: invariant
title: A step inside a partition equals the same step in the whole net
aliases: [SPEC-01/D2, SPEC-01/D2a, SPEC-01/D2b]
modules: [relativist-core/src/reduction/rules.rs, relativist-core/src/merge/]
verified_by:
  - relativist-core/src/merge/grid.rs::test_g1_chain_internal
  - relativist-core/src/merge/grid.rs::test_g1_freeport_redirect_regression
  - relativist-core/src/merge/grid.rs::test_g1_freeport_redirect_dup_dup
  - relativist-core/src/merge/grid.rs::test_g1_freeport_redirect_symmetric
  - relativist-core/src/reduction/rules.rs::test_interact_anni_with_freeport
  - relativist-core/src/reduction/rules.rs::test_interact_comm_with_freeport
  - relativist-core/src/reduction/rules.rs::test_interact_eras_with_freeport
depends_on: [concept/partition-model, invariant/rule-correctness]
status: current
---

**Statement.** For an active pair inside one partition, reducing it there produces the same agents and connections as reducing it in
the whole net. A neighbour that is a boundary sentinel is inherited like any other neighbour: the agent that takes over the
connection takes the same border id. No order between partitions may be assumed.

**Why it matters.** It is what allows workers to work without coordination: locality says a rule needs only the two agents and their
ports, and the split keeps all of those.

**How it is checked.** Rules applied next to free ports, and grid runs whose local steps rewire borders.

gap: no test reduces a chosen pair in a partition and in the whole net and compares the two step by step.
