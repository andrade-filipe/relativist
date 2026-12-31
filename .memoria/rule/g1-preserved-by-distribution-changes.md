---
type: rule
description: "Every distribution change must preserve `reduce_all(net) ≅ run_grid(net, n)` (graph isomorphism); if a change can affect it, add or extend a test asserting it."
sources: [{ resource: "90037db:CODING_STANDARDS.md#L57-L85" }, { resource: "90037db:CONTRIBUTING.md#L53-L114" }, { resource: "90037db:docs/TESTING.md#L12-L93" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`reduce_all(net) ≅ run_grid(net, n)` is the research contribution and the line CI defends. About 90 `run_grid` tests in the `merge` module exercise it.

Property-based tests (proptest) guard the algebraic invariants (confluence, structural equality modulo renaming). Regressions are checked in under `proptest-regressions/`.
