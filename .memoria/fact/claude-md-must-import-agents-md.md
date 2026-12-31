---
type: fact
description: "With both files present Claude Code reads only CLAUDE.md, so it must import AGENTS.md with an `@AGENTS.md` line; a \"see AGENTS.md\" pointer is not enough, because it does not import the file."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L391-L413" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:16:34Z" }
---
`CLAUDE.md` must import `AGENTS.md`.

Source: https://code.claude.com/docs/en/memory. The design's K6 had `CLAUDE.md` merely point at `AGENTS.md` (`docs/superpowers/specs/2026-12-17-padrao-profissional-design.md`, §7.6: "with `CLAUDE.md` pointing at it").

Check: `grep -cx '@AGENTS.md' CLAUDE.md` prints `1`.
