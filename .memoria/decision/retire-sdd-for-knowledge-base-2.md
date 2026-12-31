---
type: decision
description: "Partly out of date, open the note: SDD is retired because it is verbose and token-expensive: specs become Knowledge Base nodes, the old format leaves the live tree, and history keeps it."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-grelha.md#L8-L38" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** No generated graph serves agents over MCP: agents search the notes with `.memoria/kb` (`AGENTS.md`), and `docs/adr/0001-kb-graph-adopt-or-build.md` defers `kb-mcp`.

Raised by the maintainer (R6, 2026-12-17). Corpus then: 29 specs, 1,044 requirements, 1,146 archived files.

Knowledge source: Markdown in the repo. A generated graph serves agents over MCP, and Starlight renders the same files for humans (planner's call, maintainer may override).
