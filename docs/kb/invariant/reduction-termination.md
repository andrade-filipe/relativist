---
id: invariant/reduction-termination
type: invariant
title: Local reduction terminates; reduce_n respects its budget
aliases: [SPEC-01/I5]
modules: [relativist-core/src/reduction/engine.rs]
verified_by:
  - relativist-core/src/reduction/engine.rs::test_reduce_all_leaves_normal_form
  - relativist-core/src/reduction/engine.rs::test_reduce_n_budget_zero
  - relativist-core/src/reduction/engine.rs::test_reduce_n_exact_budget
  - relativist-core/src/reduction/engine.rs::test_reduce_n_excess_budget
  - relativist-core/src/reduction/engine.rs::test_reduce_n_partial_not_normal_form
depends_on: [contract/reduction-loop, invariant/strong-confluence]
status: current
---

**Statement.** For a terminating net `reduce_all` returns after exactly the unique interaction count of
[[invariant/this-page-does-not-exist]]. For a net that does not terminate, `reduce_n(net, budget)` returns after at most `budget` interactions
(exactly `budget` while redexes remain).

**Why it matters.** `reduce_all` on a non-terminating net loops forever; that is a documented limitation, not a bug,
because the system's premise is terminating nets. `reduce_n` is the safety valve and the granularity control the grid uses to
bound a worker's round. A real violation is `reduce_all` hanging on a terminating net, which would indicate a rule bug.

**How it is checked.** The unit tests above on small nets and budgets.

gap: no test runs `reduce_n` on a genuinely non-terminating net (the self-reproducing nets of Lafont's Fig. 3).
