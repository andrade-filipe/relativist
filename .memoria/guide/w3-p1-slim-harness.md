---
type: guide
description: "Package P1 removes 54 files (252 KB) from .claude/, keeping agents, two skills and any the maintainer names, and blocks reproduce_article/results with a Read deny rule."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L391-L413" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
status: deprecated
superseded_by: "../fact/agents-md-is-the-one-page.md"
---
**Since the switch to `AGENTS.md`:** The slim-harness package was replaced on 2026-12-30: `.claude/` holds only `settings.json` (no agents or skills), whose `Read` deny rules cover `results/locked`, `extended` and `post_fix` (docs/current-phase.md, .claude/settings.json).

P1: slim harness (Task 19; H1, H3).

The W3 plan (2026-12-24) had Phase 4 packages written on a branch and merged only after Task 22, the evals gate. That a harness change must pass the evals gate was the rule until 2026-12; now GitHub merges into `develop` once the required checks and an automatic review pass.

At planning time `.claude/` had 63 files, 306 KB and 11 skills. `CLAUDE.md` and the agent files named only two: `doc-curator` and `beck-tdd-pattern-family`.

1. Keep `.claude/agents/`, those two skills, and any the maintainer names. Remove the rest (54 files, 252 KB).
2. Fix `agents/README.md` and `docs/MAINTAINER-GITHUB-SETUP.md` (line 179), which name removed parts.
3. Add a `Read` deny rule in `.claude/settings.json` for `reproduce_article/results` (1,873 files).
4. Do not block `docs/_archive`: `researcher` is told to read it until P3.

Ready when `ls .claude/skills` prints only the kept skills and `lychee --offline CLAUDE.md docs/README.md '.claude/**/*.md'` exits 0.
