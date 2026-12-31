---
type: rule
description: "Workflows must be `zizmor` clean: the W1, W2 and W3 plans set it as a general constraint, and the coverage-delta workflow had to meet it before its PR."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L109-L124" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:16:34Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:28Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The general constraint is in the plans: W1 (2026-12-18) asks for `zizmor` clean next to its rules for Actions, and the Global Constraints of W2 (2026-12-19) and the W3 plan (2026-12-24) ask for `zizmor .github/workflows` clean.

The W2 plan (2026-12-19) also made a clean `zizmor` run an acceptance criterion for `.github/workflows/coverage.yml`, which runs PR code and posts a PR comment.
