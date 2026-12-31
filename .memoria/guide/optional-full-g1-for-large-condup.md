---
type: guide
description: "The v1 baseline only weak-checks condup 10k/50k (`--skip-g1`: agent counts per symbol); full isomorphism is an optional one-rep overnight run that adds to, never replaces, the baseline."
sources: [{ resource: "90037db:docs/benchmarks/limitations.md#L60-L99" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:12:28Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:53Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`v1_local_baseline` uses approach A at 10k and 50k: `--skip-g1` turns off structural isomorphism (`nets_isomorphic`, O(N!) backtracking) and keeps a **weak check**, `nets_match_counts`: equal live agent counts per symbol between sequential and grid. `docs/benchmarks/limitations.md` says it also compares redexes and per-rule totals, but the code does not (`relativist-core/src/bench/suite.rs:518`, `relativist-core/src/bench/isomorphism.rs:450`). It catches any divergence in those agent counts in the normal form but does not prove identical topology.

Approach B, on an idle machine, after `mkdir -p results/optional`:

```bash
./target/release/relativist bench --benchmark condup_expansion --sizes 10000 \
  --workers 2 --repetitions 1 --warmup 0 --mode local \
  --csv-detail results/optional/condup_10k_fullg1_detail.csv
```

10k takes several hours. For 50k change the size and file name (`condup_50k_fullg1_detail.csv`); it may be intractable (>12 h). `--repetitions 1` is deliberate: it is a one-off topological proof, not a timing.

- `correct=true`: reinforces the baseline and does not replace it (it is a separate run, without warmup).
- Not done in 12 h: record the wall-clock and report it in the TCC as empirical evidence of intractability, justifying approach A.
- `correct=false`: critical regression, open an issue.
