---
type: rule
description: "Changes to `net`, `reduction`, `partition` or `merge` should not regress benchmark performance meaningfully; evidence and reproduction scripts are in `reproduce_article/`."
sources: [{ resource: "90037db:CONTRIBUTING.md#L115-L175" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:14Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Changes to the core modules `net`, `reduction`, `partition`, `merge` should not regress benchmark performance meaningfully. The frozen evidence and the scripts to reproduce it are in `reproduce_article/`.
