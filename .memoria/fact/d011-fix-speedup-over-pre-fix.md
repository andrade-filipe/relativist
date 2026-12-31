---
type: fact
description: "The D-011 fix made v2 faster than pre-fix on all 32 distributed slots (0.32–0.99×, median ≈0.55) and removed all four failing slots."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L12-L37" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:29Z" }
---
- proven-by: [check](../fonte/conferencia.md)

v2 post-fix vs pre-fix: uniformly faster on every one of 32 distributed slots, ratios 0.32–0.99×, median ≈0.55. Zero failures, against four pre-fix slots that timed out or mis-reduced.

This empirically validates the `effective_arena_size` metric correction and the Bug 1/2 fixes. The fix worked only partially: v2 remains slower than v1 on TCP.
