---
type: fact
description: "`docs/roadmap.md` holds the architectural rationale for v1-excluded and v2+ features, tagged by ship status (reference, updated 2026-06-26)."
sources: [{ resource: "90037db:docs/roadmap.md#L1-L11" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`docs/roadmap.md` ("Relativist Roadmap", status `reference`, updated 2026-06-26; audience contributor, llm, researcher).

- Topics: v2, elastic grid, confluence-enabled features, delta protocol, break-even (§2.40), coordinator-as-worker, work stealing, fault tolerance, hierarchical merge, streaming, recipe generation, c_o/c_r.
- Modules: `merge`, `partition`, `protocol`, `bench`.
- Specs: SPEC-13, SPEC-19, SPEC-20, SPEC-21, SPEC-22, SPEC-25.
