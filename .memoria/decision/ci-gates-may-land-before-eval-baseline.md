---
type: decision
description: "CI steps, semgrep rules and lints may land before the eval baseline, because the baseline is pinned to a recorded variant and campaigns do not run this repo's CI."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L154-L188" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:41Z" }
---
Maintainer's decision 15 in the W3 plan (answered A on 2026-12-25): they are gates of the repository, unlike harness changes, which at that time had to wait for the baseline and their own eval gate.

That a harness change must pass the evals gate was the rule until 2026-12; now it goes into `develop` like any other change, merged by GitHub once the required checks and an automatic review pass.
