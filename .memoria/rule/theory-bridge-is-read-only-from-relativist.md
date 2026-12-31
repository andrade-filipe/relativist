---
type: rule
description: "Partly out of date, open the note: Relativist agents may read `docs/theory-bridge.md` but never edit it; changes flow only from the thesis (TCC) root, and staleness is reported."
sources: [{ resource: "90037db:docs/theory-bridge.md#L12-L44,L237-L265" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The bridge is still read-only for Relativist agents (`docs/theory-bridge.md`), but `.claude/agents/` and its `researcher`, `planner`, `implementer` and `doc-catalog` no longer exist, since `.claude/` holds only `.claude/settings.json`.

`docs/theory-bridge.md` is the local index of every ARG (argument), DISC (discussion) and REF (reference) that Relativist specs cite, because repo agents by design do not traverse upward to thesis artifacts. The bridge names `spec-critic`, `especialista-specs`, `task-splitter`, `test-generator`, `developer`, `reviewer`, `qa`, etc., and places them in `codigo/relativist/.claude/agents/`; the definitions of those seven are now in `docs/_archive/sdd-agents/`, and `.claude/agents/` has `researcher`, `planner`, `implementer` and `doc-catalog`.

- Maintained by the TCC-root `pesquisador` or a `general-purpose` agent invoked from the TCC root. Relativist agents MUST NOT edit it; edits propagate TCC root → bridge, never the reverse.
- If it is older than what a spec claims to consume, report the drift instead of proceeding: it is the integrity boundary between the academic and implementation layers.
- Its summaries are deliberately short; full content is at the source files under the thesis root, `C:\Users\Filipe\Desktop\TCC_interaction_combinators_for_grid_computing\`.
- Last updated 2026-04-24 (added ARG-005, ARG-006; DISC-009 v2, DISC-011 v2, DISC-013). TCC IDs frozen at 6 ARGs, 13 DISCs, 18 REFs, 15 ACs.
