---
type: fact
description: "With both files present Claude Code by default reads only CLAUDE.md, so CLAUDE.md must import AGENTS.md with an `@AGENTS.md` line, not just point at it."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L10-L39" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:37Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The README of the format's repository (`agentsmd/agents.md`, read 2026-12-24) calls it "a simple, open format for guiding coding agents", a README for agents, and shows free-form Markdown sections. The agents.md site itself was not opened.

Claude Code loading (https://code.claude.com/docs/en/memory, read 2026-12-24):
- By default, with both files present, it reads only `CLAUDE.md`.
- A `CLAUDE.md` with the line `@AGENTS.md` brings the other file in.
- A sentence such as "see AGENTS.md" loads it only if the model decides to open the file.
- So `CLAUDE.md` must import it, not point at it.

How other harnesses load the file was not checked.
