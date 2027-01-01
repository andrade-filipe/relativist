---
type: rule
description: "Reject a harness-change PR that mixes in code or tests, drops a fact with a wrong pointer, cites a test that does not check its statement, or alters user- or test-visible strings."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L189-L225" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The W3 plan put each harness change through the evals gate; requiring a harness change to pass that gate was the rule until 2026-12 and no longer is.

Plan task numbers in parentheses.

1. A package PR that also changes code or tests: the verdict must be about the harness only (19–21).
2. A `dropped` row whose fact is not in the place it points to (16).
3. A `verified_by` test that exists but does not check the statement; `kb check` sees only the name (16).
4. A comment rewrite that changes a string a user or a test sees (23).
