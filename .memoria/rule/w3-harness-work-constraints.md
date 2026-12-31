---
type: rule
description: "No agent starts a paid run, local cargo runs one job at a time and never next to a benchmark; that no package merges without baseline and verdict was the rule only until 2026-12."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L154-L188" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:41Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:37Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Global constraints of the W3 harness plan (2026-12-24):

- **No agent starts a paid run.** A campaign runs only when the maintainer types the command after seeing the cost.
- Until 2026-12: no package merges before the baseline has a number **and** Task 22 gave that package a verdict. This evals gate for harness changes was the rule until 2026-12; now a harness change goes into `develop` like any other, merged by GitHub once the required checks and an automatic review pass.
- One task = one issue. #63–#67 cover M4–M8; replace their placeholder acceptance with the plan's commands.
- Branch `feature/w3-<slug>` from `origin/develop`, PR into `develop`; the private repo uses its `main`.
- Whoever implements does not verify. The PR body names the reviewer and shows the done-criterion output.
- ≤ ~400 changed lines per PR, excluding deletions, lockfiles and generated files.
- Local cargo: one job at a time (`taskset -c 0-3 <cmd>`), never next to a benchmark or campaign.
- Actions pinned by full SHA, least privilege per job, `zizmor .github/workflows` clean.
- Public repo: no employer, client or private product; no eval task content; nothing on how tasks are graded.
- `reproduce_article/` and `docs/article_read_only/` are frozen: no edits, even to fix a link.
