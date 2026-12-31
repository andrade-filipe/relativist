---
type: guide
description: "Slices U0–U9 build the issue pipeline, from gh ≥ 2.108 and labels through forms, intake, Projects, sync, digest, backlog migration and GitHub MCP."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L202-L225" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **U0** (human): update `gh` (local 2.46 → ≥2.108), `gh auth refresh -s project,read:project`, confirm Settings → Planning (issue types/fields active for personal accounts) and the GitHub plan. Done: `gh --version` ≥ 2.108 and `gh project list --owner andrade-filipe` works.
- **U1** (agent): `labels.yml` (needs-triage, needs-clarification, agent-ready, agent-wip, agent-blocked, human-only, security, breaking-change, good first issue, help wanted) + `label-sync` workflow in `.github`, dry-run first. Done: dry-run lists each repo's label diff, then `gh label list -R andrade-filipe/relativist` shows them.
- **U2** (agent): issue forms (task, bug, spike) requiring problem, expected result, **acceptance as commands**, scope/out of scope, **assumptions to confirm**, spec source, autonomy. Done: a test issue from each form renders all sections.
- **U3** (agent): reusable `intake` workflow: open assumption (`- [ ]`) or no code block in acceptance → `needs-clarification`, else `needs-triage`. Done: fixture issues in a sandbox repo get the right label (test cases committed).
- **U4** (human UI + agent script): Projects "All" and "Relativist Roadmap" with the field schema and views Now, Agent queue, Needs me, Triage, By project, Stalled, Roadmap. Done: the 7 views exist and `gh project field-list` shows the schema.
- **U5** (agent): `sync-project` (cron 15 min, in `.github`) adds new issues/PRs of every repo to "All". Done: an issue from any repo appears within 15 min.
- **U6** (agent): daily `digest`, no LLM: per repo opened/closed/merged, `needs-clarification` > 3 days, `agent-wip` > 2 h, PRs without review, AI cost of the week. Done: the digest issue in `.github` gets a daily comment.
- **U7** (approval): migrate the backlog: ~32 active TASKs (5 bundles → Epics with sub-issues and `blocked by`) and 27 pending roadmap items (Spike/Feature, `needs-clarification`, Horizon "Someday"). Manifest YAML reviewed by the maintainer, idempotent (`<!-- src: TASK-0709 -->`), dry-run first. `BACKLOG.md` and `next-steps.md` get a "tracking moved to issues" header. Done: origin count = issue count and `gh issue view --json blockedBy` matches the manifest.
- **U8** (agent): first issues from the design's baseline (§3): log filter bug, missing connect timeout, vulnerable deps + bincode decision, dead Extended Tests, phantom workflow, CHANGELOG gap (v0.20–v0.23), semgrep triage. Done: 7+ issues in the Project.
- **U9** (approval): GitHub MCP: read-only server by default (`context,issues,labels,projects,pull_requests,repos`), write server only in authorized sessions, `X-MCP-Lockdown` on public repos. Done: an agent session lists "Agent queue" via MCP.

The `needs-clarification` label (U1, U3, U6, U7) was part of the rules until 2026-12, when it was retired.
