---
type: fact
description: "In v1 (4490 executions, 0 correctness failures) no run with ≥ 2 workers beat 1.0 because overhead c_o is ~2.2× reduction cost c_r, a limit that problem size does not remove."
sources: [{ resource: "90037db:docs/reference/next-steps.md#L12-L58" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The v1 campaigns (4490 executions, 0 correctness failures) confirmed `reduce_all(net) ≅ run_grid(net, n)` but gave a clean negative performance result on local/localhost hardware. With speedup `= 1 / (c_o/c_r + 1/w)` and `c_o/c_r ≈ 2.2`, speedup stays below 1 and **N cancels**: the limit is architectural. Speedup at `w=2` needs `c_o/c_r < 0.5`, a ~77% overhead reduction; that is the engineering target. Derivation: `docs/roadmap.md` §2.40.
