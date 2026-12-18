---
id: decision/dispatch-table-and-four-functions
type: decision
title: Static 3x3 dispatch table and four interaction functions for six rules
aliases: []
modules: [relativist-core/src/reduction/dispatch.rs, relativist-core/src/reduction/rules.rs]
verified_by: []
depends_on: [contract/rule-dispatch, contract/interaction-rules]
status: current
---

**Context.** Six rules over three symbols; the prototype used a nine-branch `match`, HVM4 a nested `switch` suited to 30+ tags.

**Options.** Dispatch: direct `match`, nested switch, or a static table. Implementation: six functions, or one per
rule *family*.

**Outcome.** A static symmetric 3x3 table (dispatch is data, rule logic is separate and testable on its own; correctness never
depends on table versus `match`, only on the pair-to-rule mapping). Four functions: `interact_anni` serves CON-CON (cross) and
DUP-DUP (parallel) with an internal branch on the symbol, `interact_eras` serves CON-ERA and DUP-ERA (identical topology,
only the arity-2 agent differs), `interact_comm` and `interact_void` stand alone. Six separate functions were rejected for
duplication. Pair normalization before dispatch ([[contract/rule-dispatch]]) is what lets each function assume its argument order.
