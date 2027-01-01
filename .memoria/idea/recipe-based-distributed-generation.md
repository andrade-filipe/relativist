---
type: idea
description: "Send workers a compact Recipe so each builds its own partition without the full net; SPEC-25 draft, not implemented."
serve_quando: ["\"The coordinator can't even generate or ship a net with millions of agents.\""]
sources: [{ resource: "90037db:docs/roadmap.md#L164-L196" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The coordinator emits a `Recipe` (bytes to KB) and each worker materialises its partition locally. Critical for distributed M+ agent benchmarks. SPEC-25 is Draft; milestone M7 in the roadmap's "Recommended Implementation Order".
