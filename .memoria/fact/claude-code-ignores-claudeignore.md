---
type: fact
description: "Claude Code ignores .claudeignore (and its patterns matched no file), so blocking reads needs a Read deny rule in .claude/settings.json."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L391-L413" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:16:34Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:28Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The docs say "it has no effect" (https://code.claude.com/docs/en/permissions), and the file's patterns matched no file when the W3 plan was written. The design's H3 asked to extend it to cover `docs/_archive` and `reproduce_article/results` (`docs/superpowers/specs/2026-12-17-padrao-profissional-design.md`, §7.8); the plan uses a `Read` deny rule instead, and records the change in its own table (`docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md`, row "H3: extend `.claudeignore`").
