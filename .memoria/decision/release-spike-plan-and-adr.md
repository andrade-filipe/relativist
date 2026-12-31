---
type: decision
description: "W1 only designs the release model (release-plz spike plan, CHANGELOG backfill, ADR `docs/adr/0002-release-model.md`); the build is W6."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L85-L132" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:48Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Write the release-plz spike plan (`pr_branch_prefix = "release/"`, base `main`, `publish = false`) and the CHANGELOG backfill, and record the decision in the ADR `docs/adr/0002-release-model.md`. Nothing is built before W6.
