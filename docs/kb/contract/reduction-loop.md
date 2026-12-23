---
id: contract/reduction-loop
type: contract
title: reduce_step, reduce_all, reduce_n and ReductionStats
aliases: [SPEC-03/R12, SPEC-03/R13, SPEC-03/R14, SPEC-03/R15, SPEC-03/R17, SPEC-03/R20]
modules: [relativist-core/src/reduction/engine.rs]
verified_by:
  - relativist-core/src/reduction/engine.rs::test_reduce_step_empty_net
  - relativist-core/src/reduction/engine.rs::test_reduce_step_stale_redex_discarded
  - relativist-core/src/reduction/engine.rs::test_reduce_step_reversed_pair
  - relativist-core/src/reduction/engine.rs::test_reduce_all_stats_consistency_specific
  - relativist-core/src/reduction/engine.rs::test_reduce_all_leaves_normal_form
  - relativist-core/src/reduction/engine.rs::test_reduce_n_exact_budget
  - relativist-core/src/reduction/engine.rs::test_reduce_n_stats_consistency_category
depends_on: [contract/rule-dispatch, contract/interaction-rules, concept/redex-queue, invariant/redex-queue-validity]
status: current
---

- **`reduce_step(net) -> StepResult`** dequeues pairs until it finds a valid one (stale ones are dropped
  silently), normalizes, dispatches, applies the rule, and returns `Reduced(Rule, SpecificRule)`, or
  `NormalForm` when the queue is empty. It holds **no counters**: the interaction count lives in the caller.
- **`reduce_all`** loops `reduce_step` to normal form and returns `ReductionStats`. It does not terminate on a
  non-terminating net (out of scope by premise; use `reduce_n`).
- **`reduce_n(net, budget)`** performs at most `budget` interactions, stops at once at normal form, returns the
  stats of what it did. Budget 0 does nothing.
- **`ReductionStats`** carries `total_interactions`, the four category counts (`anni`, `comm`, `eras`, `void`)
  *and* `interactions_by_rule: [u64; 6]` in the canonical order of [[contract/rule-dispatch]]. Both
  breakdowns are mandatory: workers report per-rule counts to the coordinator and the metrics export them.
  Category sums and the per-rule array must agree with `total_interactions`.
- **Cost model:** each interaction is O(1) amortized and `reduce_all` is O(S + K), S interactions and K stale
  entries discarded; no step may scan the net ([[decision/incremental-redex-queue-fifo]]).
- **Debug builds** run `assert_all_invariants()` after every applied rule ([[invariant/port-linearity]]).
  `FreePort` ends are skipped by that check because they are one-sided mid-reduction ([[concept/freeport-and-border]]).

```text
let stats = reduce_all(&mut net);   // stats.total_interactions == S, identical for any strategy (T7)
```
