---
type: fact
description: "As of 2026-12-25 no check blocks issue readiness, plan OK, stopping, evidence, TDD order, test count, unwrap, invariants, pub, English or frozen folders."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L81-L119" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:23:05Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

These are the rules of the new `AGENTS.md` (#93, `f7ea4c1`, read on 2026-12-25) that only report, or have no check.

**Reports only** (seen, can be ignored):
- Start only on `agent-ready`: `intake.yml` checks issue form and removes the label, but runs only once on `main` (#80); no check until then. No check that a PR has such an issue.
- Effort above 3, prove the riskiest assumption first: CodeRabbit review line in #93, once the app is installed.
- Stop on an unconfirmed contract assumption: `intake.yml` for assumptions written in the issue, after #80; never for unwritten ones.
- Test first: `mutants.yml` (changed core lines) and `coverage.yml` (total vs `develop`) show a weak test, not a late one.
- Core test beside the code: the mutants job runs only library tests.

**No check:**
- Say so when document and code disagree; `human-only` issues are not for agents; stop when rule and task conflict.
- Core/wire/security plan OK before code (as read on 2026-12-25, a person before merge only: the maintainer approved every PR).
  - That only the maintainer merges into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.
- Show evidence and say what was not run (PR template asks for evidence only after #83).
- Research/plan/implement, one logical change per PR.
  - The RPI pipeline was the mandatory way of working until 2026-12; it is no longer mandatory.
- Library test count does not drop (T1 proposed).
- No `unwrap()` in production (L2 proposed; 23 places to fix first).
- Comment the interaction rule or invariant; name the invariant in the PR and update its document (template asks to update living docs only).
- `pub` only for real public API; everything in English.
- Frozen `reproduce_article/`, `docs/article_read_only/`, `docs/_archive/`: F1 proposed, waits for #52 and the release path, and of `reproduce_article/` covers only `results/`.
