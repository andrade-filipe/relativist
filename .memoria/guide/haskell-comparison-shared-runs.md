---
type: guide
description: "The Haskell comparison runs the v1 prototype on the same machine as Rust, on TreeSum, DualTree, EP-ERA and CON-DUP with 1, 2 and 4 workers, and compares five trend metrics."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L342-L400,L591-L646" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Prototype: `grid_computing_interaction_combinators_prototype_v1`, Grid Local mode, on the same machine as the Rust runs (controls hardware).

| Benchmark | Haskell sizes |
|---|---|
| TreeSum | 16, 64, 256 |
| DualTree | d=6, 8, 10, 12, 14 |
| EP-ERA | 1K, 10K |
| CON-DUP | 50, 100, 1K |

```bash
cd codigo/grid_computing_interaction_combinators_prototype_v1
cabal run benchmark -- --csv ../relativist/results/haskell_baseline.csv
```

Compare:
- speedup direction with more workers (up, down, flat = no significant change);
- super-linearity, speedup above K at K workers (yes/no per benchmark);
- break-even size where speedup crosses 1.0 (order of magnitude);
- the dominant overhead phase;
- correctness (pass/fail).

Do not compare absolute wall-clock or MIPS (a 10–100× gap is expected from GHC runtime, laziness and GC), or payload size (Haskell `[Int]`, 8 bytes per Int on 64-bit, vs compact bincode).
