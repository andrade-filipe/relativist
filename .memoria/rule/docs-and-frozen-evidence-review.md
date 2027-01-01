---
type: rule
description: "Check docs facts (commands, flags, paths, numbers) against code, not wording; any data or result change under reproduce_article/ is an error."
sources: [{ resource: "90037db:.coderabbit.yaml#L1-L114" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- `docs/**/*.md`: check commands, flags, paths and numbers against the code. No comments on wording or grammar.
- `reproduce_article/**`: frozen evidence of a published article. Any change to data or results is an error: say so.
