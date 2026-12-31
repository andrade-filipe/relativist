---
type: fact
description: "The missing changelog sections (v0.11.0 and v0.20.0–v0.23.0) were hand-written in #70; W6 must still move `[Unreleased]` and verify old sections stay untouched."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L144-L179" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:46Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The sections missing on 2026-12-18 (v0.11.0 and v0.20.0–v0.23.0) were written by hand in #70, so release-plz only generates what comes after. Left for W6:
- Move what is under `## [Unreleased]` into the first generated section (F9: how release-plz treats a populated body is not verified).
- Check in the sandbox that `release-plz update` adds its section above existing ones without touching them.
