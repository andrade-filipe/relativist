---
type: guide
description: "Phase 3 v2 compares two independent axes, bincode+delta and zero-copy+delta, and must not start until the v2 localhost canonical baseline is locked and both builds compile."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L12-L52" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Each axis locks its own baseline against the Phase 2 Docker canonical:
- **Axis 1, bincode + delta (default build):** replicates `reproduce_article/results/locked/v2_post_d012_baseline_2026-05-05/` on a real LAN.
- **Axis 2, zero-copy + delta (`--features zero-copy`):** same matrix, against `v2_zero_copy_baseline_<date>/`, which is still to be locked. Expected, not measured: lower `compute` (deserialize CPU) and slightly higher `network` (rkyv archive larger than bincode).

Prerequisites: `v2_post_d012_baseline_2026-05-05` locked, and both `cargo build --release` and `cargo build --release --features zero-copy` succeed.
