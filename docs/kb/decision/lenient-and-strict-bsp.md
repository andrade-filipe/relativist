---
id: decision/lenient-and-strict-bsp
type: decision
title: "After the merge: reduce everything (lenient) or one step per redex (strict)"
aliases: [SPEC-05/R15, SPEC-05/R17, SPEC-05/R18, SPEC-05/R30a, SPEC-05/R40]
modules: [relativist-core/src/merge/grid.rs, relativist-core/src/reduction/engine.rs, relativist-core/src/protocol/coordinator.rs]
verified_by:
  - relativist-core/src/merge/grid.rs::test_strict_bsp_con_cascade_multi_round
  - relativist-core/src/merge/grid.rs::test_strict_bsp_g1_vs_lenient
  - relativist-core/src/protocol/coordinator.rs::strict_mode_ends_when_the_only_redex_is_on_the_border
depends_on: [contract/merge, invariant/grid-termination]
status: current
---

**Context.** Resolving a border redex, above all by CON-DUP, can create more redexes, so border work can far exceed the number of borders.

**Options.** (a) Reduce only the border pairs and leave the rest (the prototype's `foldl`): incomplete within the round. (b) `reduce_all`
on the merged net. (c) One step on each border redex and defer what it creates. (d) Leave all border redexes to the next round's
workers: **wrong**, no worker ever holds both agents of a redex cut by every partitioning, so it is
never reduced and the loop never ends.

**Outcome.** Two modes, same result and same total interactions.
- **Lenient** (default): (b). One round; expected faster for small and medium nets, where an extra round costs more than reducing at the coordinator.
- **Strict** (`strict_bsp = true`): (c), `reduce_border_once`. Rounds show how cross-partition cascades behave and what each round trip
  costs, which lenient mode hides. A diagnostic and measurement mode, not the default.
