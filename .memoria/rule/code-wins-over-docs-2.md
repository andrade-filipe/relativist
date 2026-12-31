---
type: rule
description: "Partly out of date, open the note: If a document and the code disagree about behaviour, the code is right: fix the document; search docs/README.md by keyword first."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L40-L105" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** AGENTS.md is no longer a draft but the active page for every agent, and it says docs/specs/ says what was meant and docs/kb/ holds the reasons behind the design, with the code winning (AGENTS.md).

From the AGENTS.md draft (not yet active):
- `docs/README.md`: the catalog. Search it by keyword first.
- `docs/current-phase.md`: what is being worked on, and what waits for the maintainer.
- `docs/kb/` (`README.md`): why things are as they are (invariants, contracts, concepts, decisions).
- `docs/adr/`: decisions about the project.
- `docs/specs/` is retired and being migrated to `docs/kb/`.
- When a document and the code disagree about behaviour, the code is right: fix the document.
