---
type: guide
description: "M7's `scripts/spec-refs.*` rewrites `SPEC-02 R6` to plain node ids via `aliases`, lists ambiguous cases for a human, and must reconcile its counts with an independent grep."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L353-L390" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:32Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Class A in the plan: a tool with tests; no source file changes yet.

- `SPEC-02 R6` becomes the node id using `aliases`. Ranges, bare `SPEC-19`, `dropped` items and references inside strings are listed for a human, never guessed.
- Write the plain id (`invariant/port-linearity`), not tracey syntax: the tracey spike moved to K8 and its ids need a dot.
- Done when tests pass and a dry run on `relativist-core/src` prints counts where rewritten + listed = total, and total equals an independent `grep` count of that folder, above 0.
