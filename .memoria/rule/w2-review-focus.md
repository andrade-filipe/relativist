---
type: rule
description: "W2 tools must report malformed input without panic, call thin eval data inconclusive, give fork PRs no write token, and execute nothing for unapproved or over-cap paid cells."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L34-L66" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:14Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. `kb check` on a malformed node (bad YAML, missing `id`, id ≠ path): finding with `file:line`, exit 0 in report mode, exit 1 with `--strict`, never a panic (pinned in Task 4).
2. `stats.py` with tasks in only one folder, unequal trials, a trial with no reward, or a big effect on too few tasks: pair on the intersection, print counts, `inconclusive` below `--min-tasks` (Task 5).
3. Q4/Q5 on a fork PR: job green with a summary, no comment job runs, no write token used (Tasks 2 and 3: the `if:` condition lives in the comment job; the comment-body script has a unit test; the fork path is verified by reading, stated in the PR body).
4. `campaign.py` with a paid cell lacking `approved_by`/`approved_on`, or an estimate above `spend_cap_usd`: table printed, exit 2, nothing executed (Task 5).
