---
type: rule
description: "Partly out of date, open the note: Confirm assumptions before writing a spec, keep specs short with executable acceptance, prove the riskiest assumption first, and verify separately."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L10-L63" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** Assumptions behind anything a later commit can undo are no longer confirmed first: the agent follows its own recommendation and lists it under "Decided for you", asking only about what cannot be undone (AGENTS.md, "When to stop and ask").

**Why:** the agent error rate stayed high; the trigger was a whole UI built on a spec assumption never confirmed.

Practices: clarification before spec; short specs with executable acceptance; thin slices that prove the riskiest assumption first; separate verification.
