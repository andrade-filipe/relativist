---
type: rule
description: "A full core mutation run takes about 2 h locally, so it is a scheduled job and never a PR gate."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L93-L143" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Run the full `reduction/` + `partition/` mutation sweep as a scheduled job (≈ 2 h locally). Never make it a PR gate.
