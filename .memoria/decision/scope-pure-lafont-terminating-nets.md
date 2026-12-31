---
type: decision
description: "Scope is pure Lafont IC (three symbols, no labels) on terminating nets (premise P6), because the question is correctness of distributed reduction, not expressiveness; whether to add labels later is still a pending decision (roadmap §2.42)."
sources: [{ resource: "90037db:docs/theory/interaction-combinators.md#L69-L106" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:16Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:00Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`docs/theory/interaction-combinators.md` calls labelled HVM/Bend-style extensions out of scope and points to roadmap §2.42. That roadmap item is itself still open: its heading and its status both say "Decision pending". Labels would come in if HVM/Bend compatibility is strategically prioritized; if Relativist remains pure Lafont IC, the item is not needed but the HVM bridge is limited.

Non-terminating nets are out of scope: the model is defined for terminating ones.
