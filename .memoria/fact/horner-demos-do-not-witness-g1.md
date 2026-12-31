---
type: fact
description: "The Horner demos do not witness G1: `compute --codec` ignores `--workers`, so demo 2 vs 3 and demo 4 vs 5 are the same sequential run repeated."
sources: [{ resource: "90037db:docs/demos/horner-g1-demonstration.md#L131-L218" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:17Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:11Z" }
status: deprecated
superseded_by: horner-demos-run-on-the-grid.md
---
**True until #134 (2026-12-31).** Now `--workers` splits the net on this path.

- proven-by: [check](../fonte/conferencia.md)

What the demos in docs/demos/horner-g1-demonstration.md do and do not show:

- **G1 (Fundamental Property):** not shown. The document presents demo 2 == demo 3 (W=4) and demo 4 == demo 5 (W=8) as sequential vs distributed, but the `--codec` path ignores `--workers` and always runs `reduce_all` (`run_compute_with_encoder` in `relativist-core/src/commands.rs`). No net is split into 8 fragments or merged.
- **Determinism:** each demo is deterministic in interaction count (0, 11, 11, 11, 11).
- **Strong confluence (Lafont 1997), unique normal form:** not shown either. `bit_length` and `value` are the same across runs, but no run used a different partitioning.
- **Input robustness:** demo 7, the `MAX_CHURCH_NAT` bounds check, no panic.

The comparison of `reduce_all` with `run_grid` for Horner at W = 2, 4 and 8 is in `relativist-core/tests/horner_distributed_g1.rs`, in-process. Its Docker TCP test is an ignored placeholder.
