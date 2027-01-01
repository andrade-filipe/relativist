---
type: guide
description: "Partly out of date, open the note: Migrate `docs/_archive` backlog through a manifest the maintainer approves, then a dry run and an idempotent apply."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L85-L132" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:27Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:27Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The note calls `needs-clarification` retired, but the tree's intake gate still says it applies that label to issues (`.github/workflows/intake.yml`).

- Script: `.github/scripts/migrate-backlog.mjs`. Manifest: `docs/_archive/backlog/migration-manifest.yaml`.
1. Build the manifest: active TASKs in `docs/_archive/backlog/` become Epics with sub-issues and `blocked by`; the roadmap in `docs/_archive/next-steps.md` becomes Spike/Feature, `needs-clarification`, Horizon Someday.
   - The `needs-clarification` label was in use until 2026-12, when it was retired.
2. The maintainer reviews the manifest. This is the approval.
3. Dry run prints the issue plan; apply; a re-run is a no-op.

Done: origin count equals issue count, and `BACKLOG.md` and `next-steps.md` get a "tracking moved to issues" header.
