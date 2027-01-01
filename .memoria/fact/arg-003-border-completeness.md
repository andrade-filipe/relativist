---
type: fact
description: "ARG-003 argues the centralized merge loses no border redex and terminates at the unique normal form; strength Moderate, v1 empirical coverage 1 of 6 rules."
sources: [{ resource: "90037db:docs/theory-bridge.md#L45-L60" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

2026-03-25. Moderate: strong by construction, empirical coverage 1/6 rules in v1.

- Premises: R1 border redex anatomy; R2 two origins (cut, and emergent via CON-DUP); R3 FreePort references a wire, not an agent; R4 C1–C3 from ARG-002; R5 strong confluence; R6 split/merge/remap correctness; R7 multi-round cycle.
- Thesis: bidirectional FreePort + exhaustive `findBorderRedexes` + sequential coordinator resolution + round cycle guarantees (a) no existing border redex is lost, (b) emergent ones from CON-DUP are caught next round, (c) the cycle terminates at the unique normal form.
- Dependents: SPEC-06/SPEC-13 (BSP coordinator), SPEC-05 (merge); underpins ARG-001 P3.
- Basis: DISC-005 v2 (+ DISC-003 v2, DISC-004 v2).
- Source, in the thesis repo `TCC_interaction_combinators_for_grid_computing`: `discussoes/argumentos/ARG-003-protocolo-completude-fronteira.md`.
