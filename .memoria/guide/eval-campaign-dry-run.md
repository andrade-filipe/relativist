---
type: guide
description: "`campaign.py dry-run` only prints the cost table and exits 2 on any unapproved paid cell or a total above the spend cap; it never runs anything."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L168-L211" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Files: `shared/campaign.py`, `shared/stats.py`, `shared/tests/{test_campaign,test_stats}.py`, `shared/tests/make_fixtures.py` (writes Harbor-shaped job folders), `shared/tests/fixtures/`, `relativist/campaigns/baseline.yaml`.

`campaign.yaml`: `name`, `tasks` (glob relative to the project dir), `trials`, `spend_cap_usd`, `cells: [{id, harness, harness_version, model, cost_mode (local|subscription|api), variant, est_usd_per_run, approved_by?, approved_on?}]`.

`uv run shared/campaign.py dry-run <campaign.yaml>` always prints the table (cell, tasks, trials, runs, est. USD, `BLOCKED` reason) and totals. Exit 2 if an `api`/`subscription` cell lacks `approved_by` or `approved_on`, or the estimate > `spend_cap_usd`; else 0. `baseline.yaml` (Claude Code subscription + mini-swe-agent control) is left unapproved, so it exits 2 by design.

Test cases: paid cell without `approved_by`, without `approved_on`, above cap, local without approval (exit 0), exactly at cap (exit 0), table printed in every case, nothing executed. Run: `uv run --with pytest==8.4.1 --with pyyaml==6.0.3 pytest shared/tests`. PR: `feat(shared): campaign dry-run (E6) and paired bootstrap statistics (E8)`.
