---
id: invariant/strong-confluence
type: invariant
title: Strong confluence, unique normal form and invariant interaction count
aliases: [SPEC-01/T4, SPEC-01/T6, SPEC-01/T7, SPEC-03/R23]
modules: [relativist-core/src/reduction/, relativist-core/src/merge/grid.rs]
verified_by:
  - relativist-core/src/merge/grid.rs::test_g1_con_dup_border
  - relativist-core/src/merge/grid.rs::test_g1_four_workers
  - relativist-core/src/merge/grid.rs::test_g1_chain_internal
  - relativist-core/src/merge/grid.rs::test_strict_bsp_g1_vs_sequential
  - relativist-core/src/reduction/engine.rs::test_reduce_step_reversed_pair
depends_on: [invariant/port-linearity, invariant/active-pairs, invariant/rule-correctness]
status: current
---

**Statement.** (T4) If one net reduces in one step to `v` by redex `r1` and to `v'` by a distinct redex `r2`, both
reduce in one more step to a common net (the diamond property; Lafont 1997, Prop. 1, which covers the self-interacting
rules CON-CON, DUP-DUP, ERA-ERA). Two consequences, **for terminating nets only**: (T6) the normal form is unique up to
`AgentId` renaming; (T7) the number of interactions to reach it is the same for every strategy.

**Why it matters.** This is the premise (P1) the whole distributed design rests on. The engine must therefore impose **no
ordering** on redex selection: correctness may never depend on queue order, which is why a plain FIFO is enough
([[decision/incremental-redex-queue-fifo]]). Distributed overhead benchmarks also assume T7 (cost model is
strategy-independent). Non-terminating nets have no normal form; confluence does not give determinism there, and Relativist
only runs terminating nets.

**How it is checked.** T4 is not tested directly (enumerating redex pairs is impractical); it holds if T1-T3 and
[[invariant/rule-correctness]] hold. Empirically, the fundamental property G1 is tested: a distributed (grid) run reaches
an equivalent normal form and the *same* `total_interactions` as sequential `reduce_all` (`test_g1_*`,
`test_strict_bsp_g1_vs_sequential`).

gap: no test reduces one net under two different local strategies (e.g. LIFO vs FIFO) and compares normal forms and
interaction counts; T6 and T7 are only exercised through sequential-versus-grid comparison.
