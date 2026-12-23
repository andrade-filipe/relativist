---
id: contract/rule-dispatch
type: contract
title: Rule dispatch and pair normalization
aliases: [SPEC-03/R1, SPEC-03/R8, SPEC-03/R9]
modules: [relativist-core/src/reduction/dispatch.rs]
verified_by:
  - relativist-core/src/reduction/dispatch.rs::test_get_rule_all_9_combinations
  - relativist-core/src/reduction/dispatch.rs::test_get_rule_symmetry
  - relativist-core/src/reduction/dispatch.rs::test_get_specific_rule_all_9_combinations
  - relativist-core/src/reduction/dispatch.rs::test_normalize_pair_reversed
depends_on: [contract/net-types, decision/dispatch-table-and-four-functions]
status: current
---

Exactly six rules cover all nine symbol pairs; no pair may lack a rule. `get_rule(a, b)` maps a symbol pair
to one of four categories in O(1) and `get_specific_rule` to one of six, in the **canonical order**
`[CON-CON, CON-DUP, CON-ERA, DUP-DUP, DUP-ERA, ERA-ERA]` (= `SpecificRule` discriminants 0..=5). That order is
a cross-module contract: it indexes `ReductionStats.interactions_by_rule`, the per-worker round statistics
and the `interactions_by_rule_total` metric, so it must not be reordered.

| | Con | Dup | Era |
|---|---|---|---|
| **Con** | Anni | Comm | Eras |
| **Dup** | Comm | Anni | Eras |
| **Era** | Eras | Eras | Void |

`normalize_pair` orders the two agents so `symbol(a) <= symbol(b)` (Con < Dup < Era) **before** any
`interact_*` is called. The rule functions rely on it: `interact_comm` receives `(Con, Dup)`, `interact_eras`
receives `(Con|Dup, Era)`, `interact_anni`/`interact_void` receive equal symbols. Calling a rule function
with an un-normalized pair is a bug, not a handled case.
