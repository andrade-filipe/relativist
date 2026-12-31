---
type: decision
description: "Strict BSP (--strict-bsp) was added as an opt-in because reduce_all after merge collapsed every run into one BSP round; lenient stays default to avoid regressions."
sources: [{ resource: "90037db:docs/benchmarks/limitations.md#L12-L59" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:43Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Up to v0.9.x `run_grid` (`src/merge/grid.rs`) ran `reduce_all(&mut merged_net)` in RESOLVE BORDERS after each merge, draining the whole queue including new cross-partition cascades. Every run ended in exactly one BSP round whatever the topology.
- That made per-round cost measurement illusory and diverged from SPEC-09 (`Rounds = d` for DualTree).
- Fix: opt-in `strict_bsp=true` in `GridConfig` (CLI `--strict-bsp`) replaces `reduce_all` with `reduce_border_once` (`src/reduction/engine.rs`): the current queue is processed exactly once, new cascades wait for the next round.
- Default stays lenient (`false`): zero regression on the 643+ tests.

See `docs/specs/SPEC-05-merge.md`, "Lenient vs Strict BSP".
