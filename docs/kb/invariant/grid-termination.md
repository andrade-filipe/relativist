---
id: invariant/grid-termination
type: invariant
title: The round loop ends for terminating nets
aliases: [SPEC-01/D6, SPEC-05/R30]
modules: [relativist-core/src/merge/grid.rs, relativist-core/src/protocol/coordinator.rs]
verified_by:
  - relativist-core/src/merge/grid.rs::test_strict_bsp_era_era_single_round
  - relativist-core/src/merge/grid.rs::test_strict_bsp_dual_tree_depth4_multi_round
  - relativist-core/src/merge/grid.rs::test_run_grid_max_rounds_zero
  - relativist-core/src/protocol/coordinator.rs::strict_mode_ends_when_the_only_redex_is_on_the_border
depends_on: [invariant/strong-confluence, invariant/border-redex-completeness, decision/lenient-and-strict-bsp]
status: current
---

**Statement.** For a net with a normal form, `run_grid` ends: after at most 1 round in lenient mode (0 if already in normal form),
and in strict mode after no more rounds than the total number of interactions.

**Why it matters.** Every round must perform at least one interaction of a finite, strategy-independent budget. In strict mode this is
true only because the coordinator reduces each border redex once: a redex that every partitioning cuts would otherwise never be held
by a worker. A terminating net that does not converge means a lost redex detection or a split/merge bug.

**How it is checked.** The tests above, including the net whose only redex is always on the border.

gap: no test asserts `rounds(lenient) <= rounds(strict)`, or runs a non-terminating net into a non-zero `max_rounds`.
