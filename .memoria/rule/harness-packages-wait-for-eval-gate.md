---
type: rule
description: "Under the W3 plan (eval gate retired in 2026-12), each package changing what agents read was a one-variant draft PR held for the gate, with both gate arms starting from one recorded `develop` commit."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L353-L390" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:32Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Waiting for the eval gate was the rule until 2026-12 and is retired; these sources name no replacement. The A/B technique below remains usable.

The three Phase 4 packages of the W3 plan were to be written on a branch at once and merged only after Task 22.

- Each is one draft PR titled `[do not merge: waits for the eval gate]` with one variant.
- Both arms of a gate come from one recorded commit of `develop`, which already has the earlier packages, and differ only in the package. `develop` keeps moving while the KB line merges, so "today's `develop`" is not a base.
- The plan's note "Why B → C: all three change what agents read" justifies the B → C class of these packages (other tasks in the plan are tagged class A).
