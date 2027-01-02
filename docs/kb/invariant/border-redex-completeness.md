---
id: invariant/border-redex-completeness
type: invariant
title: Every border redex is eventually reduced
aliases: [SPEC-01/D3, SPEC-01/D3a, SPEC-01/D3b, SPEC-01/D3c, SPEC-01/D3d, SPEC-01/D5c, SPEC-05/R12, SPEC-05/R31, SPEC-05/R32, SPEC-05/R33, SPEC-04/R25]
modules: [relativist-core/src/merge/]
verified_by:
  - relativist-core/src/merge/grid.rs::test_run_grid_era_era_border
  - relativist-core/src/merge/grid.rs::test_run_grid_con_con_border
  - relativist-core/src/merge/grid.rs::test_g1_con_dup_border
  - relativist-core/src/merge/grid.rs::test_strict_bsp_con_cascade_multi_round
  - relativist-core/src/merge/core.rs::test_merge_border_wire_restored
  - relativist-core/src/protocol/coordinator.rs::strict_mode_ends_when_the_only_redex_is_on_the_border
depends_on: [contract/merge, contract/free-port-index, invariant/partition-conditions]
status: current
---

**Statement.** After each merge every border redex, pre-existing or emergent, is detected, and the loop does not finish while any
remains: if the net has a normal form, the grid reaches it. Both agents of such a pair are in one net before a rule touches them.

**Why it matters.** A lost border redex is a lost step: the result still contains an active pair and differs from the sequential one.

**How it holds, by construction.** Every cut wire is in the border map; the merge restores all of them through `connect`, which
queues principal-principal pairs; the loop repeats while the queue is non-empty. There is no separate border-redex search (the
prototype had one), so `connect` missing a pair would break this silently.

**How it is checked.** The tests above.
