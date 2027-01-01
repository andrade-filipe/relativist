---
type: guide
description: "W1 plan: `sync-project.yml` adds missing open issues/PRs to the \"All\" Project every 15 min, then at least 7 labelled baseline issues are opened."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L85-L132" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:14Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Planned steps (unticked in the plan).

**Sync (U5)**
- File: `.github/.github/workflows/sync-project.yml`, cron `*/15 * * * *` plus dispatch.
- Secret `PROJECT_TOKEN`: classic PAT with `project, repo` if decision D1 = personal; an App token if D1 = org.
- It lists open issues and PRs of the configured repos (start: Relativist) and adds missing ones to "All".
- Done: an issue created in Relativist appears in "All" within 15 min (check one run).

**First issues (rest of U8)**, open, labelled and in the Project:
- CHANGELOG gap v0.20–v0.23
- semgrep triage (18 findings)
- machete findings (4 deps)
- `kb` migration epic (M-slices with sub-issues)
- Q6 and Q3 of the W1 plan

Done: at least 7 issues from the baseline in "All".
