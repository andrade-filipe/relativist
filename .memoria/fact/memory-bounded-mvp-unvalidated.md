---
type: fact
description: "The pipeline for nets larger than coordinator RAM is structurally done (D-010) but not validated empirically (Phase 3 LAN scope)."
sources: [{ resource: "90037db:docs/reference/next-steps.md#L59-L88" }, { resource: "90037db:docs/roadmap.md#L197-L236" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Target: `ep_annihilation_con=100M` with a 1 GB coordinator and 4 workers of 2 GB each.

MVP, all done in D-010: 2.28 round-robin streaming partitioner (~80 lines), 2.27 streaming generator for `ep_annihilation_con` (~100), 2.30 chunked generation loop (~150), 2.35 border-only merge (~200; partial via D-005).

Order after D-006..D-012:
- **A, quick wins (done):** 2.33 arena recycling (D-009), 2.34 coordinator-free round (helper shipped, full integration pending).
- **B, streaming foundation (done):** 2.28, 2.27, 2.30.
- **C, eliminate coordinator memory (partial):** 2.35 delta merge (subsumed in D-005); 2.29 recipe-based generation (SPEC-25 draft); 2.36 lazy generation (partial via D-010 pull-dispatch).
- **D, supplementary:** 2.32 sparse net (done, D-009); 2.31 memory-mapped net (low priority).

Recipe-based generation (coordinator sends a compact recipe, each worker materialises its partition) is needed for genuinely M+-agent distributed benchmarks without a full-net bottleneck.
