---
type: rule
description: "Partly out of date, open the note: Plan checkboxes are not updated; current status is in docs/current-phase.md and open issues, and whoever closes a wave updates that page."
sources: [{ resource: "90037db:docs/current-phase.md#L12-L43" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** An issue now closes when its fix reaches the default branch, which is develop since 2026-12-30, not main (docs/current-phase.md).

Plans are dated records, not live task lists. `docs/current-phase.md` and the GitHub issues say what is done. An issue closes when its fix reaches `main`, so some open issues are already solved on `develop`. Whoever closes a wave updates the page.
