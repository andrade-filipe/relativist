---
type: rule
description: "Adopt a mature tool before building custom harness machinery, and add no tool that does not feed a gate, a dashboard or an eval."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L10-L63" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Build only what no mature tool covers (design §7.12).

**Why:** custom harness work (context, rules, hooks, gates) keeps growing while mature tools already cover big parts of it: a risk of rebuilding what exists.

**Anti-goal:** a wall of tools nobody reads.
