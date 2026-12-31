---
type: idea
description: "Demo it in a draft PR: weaken one assertion and touch the body of the function whose mutant it kills, then confirm the check names the survivor."
serve_quando: ["I added a CI check that is always green and need to prove it really catches a weak test or defect."]
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L80-L108" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Planned as the done-when for mutation testing (Q4):

1. Branch `demo/w2-mutants-weak-assert` from the feature branch.
2. Weaken one assertion in a `reduction/` test AND touch a line inside the body of the function whose mutant that assertion kills (a comment line inside the body is enough). Without the touch, in-diff mutation selects nothing from that function.
3. Check locally first: `cargo mutants --list --in-diff <diff>` selects ≥1 mutant.
4. Open a draft PR into `feature/w2-mutants`, confirm the comment names the surviving mutant, link it in the Q4 PR body, close the demo PR and keep the branch.
