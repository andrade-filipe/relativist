---
type: idea
description: "Tab 3 sets Haskell and Rust speedup trends side by side; the planned Rust cells were expectations, several still TBD, not measurements."
serve_quando: ["I am writing the article's Haskell-versus-Rust table and need its layout and the trends expected beforehand."]
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L342-L400" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:13Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Columns: Benchmark, Size, Metric (speedup vs workers), Haskell trend, Rust trend, Notes.

| Benchmark | Haskell | Rust (planned expectation) | Note |
|---|---|---|---|
| EP-ERA 10K | up, super-linear | up, linear | O(N²) `findRedexes` artifact gone |
| DualTree d=14 | down (0.18× at 4w) | down, less severe | faster `reduce_all`, no remap overhead |
| CON-DUP 1K | inconclusive (4 points) | up/flat/down, TBD | key contribution: resolve Profile B |
| TreeSum 256 | up, moderate | up/flat, TBD | pragmatic encoding, not pure IC |
