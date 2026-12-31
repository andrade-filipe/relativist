---
type: decision
description: "Evals run on the maintainer's laptop, not GitHub runners, because tasks are private and runs may spend tokens; nightly smoke is local-model only and paid cells are manual."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L173-L201" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Harbor needs Docker, so Docker Desktop must be running.
- Nightly smoke uses a local model only (zero token cost) or does not run.
- Paid cells are always manual (`campaign.yaml` + `approved_by`).
- The harnesses under test are named in the private eval repo, not in the public one.
