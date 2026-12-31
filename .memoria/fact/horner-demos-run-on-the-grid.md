---
type: fact
description: "Since #134 `compute --codec horner --workers N` reduces on the in-process grid, so demos 3, 5 and 6 are grid runs; 3 and 5 decode to the value of their sequential pair. Small cases of G1 (1 round, no network), not a proof."
sources: [{ resource: "428c707:relativist-core/src/commands.rs#L738-L869" }, { resource: "428c707:relativist-core/src/commands.rs#L1765-L1799" }, { resource: "428c707:relativist-core/tests/horner_distributed_g1.rs" }, { resource: "428c707:docs/demos/horner-g1-demonstration.md#L49-L197" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T20:22:03Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T20:23:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **What changed:** both paths of `compute` share `reduce_and_report`. With `--workers N` it calls `run_grid` and prints `Workers:` and `Rounds:`; without it, `reduce_all`. `--metrics` is written only with `--workers`.
- **What the demos show:** demo 2 == demo 3 (W=4) and demo 4 == demo 5 (W=8) compare a sequential run with a grid run. Demo 6 has no sequential pair on the page. Each grid run takes 1 round, inside one process, with no TCP.
- **What they do not show:** they compare the decoded value, not the net. `relativist-core/tests/horner_distributed_g1.rs` covers more inputs at W = 2, 4 and 8; its Docker TCP case is an ignored placeholder.
- **Unit test:** `run_compute_codec_with_workers_matches_sequential`, in `commands.rs`.
