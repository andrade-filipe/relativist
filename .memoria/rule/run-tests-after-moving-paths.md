---
type: rule
description: "Risk notes of the 2026-06 docs reorg: run the suite even for comment-only edits (a path-guard test once caught a move), and leave `reproduce_article/` in place to avoid re-breaking 5 path-guards."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-26-llm-native-documentation-design.md#L104-L152" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Comments do not affect tests, but the reorg planned to run the suite anyway: last time a path-guard test caught a move.
- No `reproduce_article/` move: it would re-break the 5 path-guards.
- Moving `specs/` shifts relative links: same mechanical sweep discipline as the prior reorg (token-level, verify with grep, leave `docs/_archive/**` frozen).
