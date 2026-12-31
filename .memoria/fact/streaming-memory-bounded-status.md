---
type: fact
description: "Streaming generation (--chunk-size, D-010/SPEC-21) and partitioning (--streaming-strategy) exist as library and bench code, but the coordinator does not use them: it still loads the whole net before partitioning."
sources: [{ resource: "90037db:docs/roadmap.md#L126-L163" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:14Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:50Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Roadmap 2.27-2.36, enabled by confluence.

Goal: coordinator memory independent of total net size by streaming generation, partitioning and merging. v1 holds the full net once before partitioning, and the networked coordinator still does: it loads the whole net from the input file and calls `split`. The source excerpt covers only 2.27 and 2.28, both marked DONE in the roadmap (2026-06-26).

- **2.27 streaming generation, in the bench harness only:** `bench --chunk-size N` yields N-agent chunks through a producer-consumer pipeline; exercised by the `bench-tcp` docker-compose profile. The harness (`bench/suite.rs`) assembles the chunks back into one full `Net` before `run_grid`. Generators: `ep_annihilation` and `dual_tree` stream natively; the roadmap also lists `condup_expansion`, but in the code it uses the default, which builds the full net and emits it as one batch. R10b/c free-list recycle is integrated under streaming (Strategy A streaming gate, Strategy B `BorderClean`).
- **2.28 streaming partitioning, library code only:** round-robin (default) and FENNEL (heuristic) are the values of `--streaming-strategy`; the roadmap also lists hash, which the code does not have. FENNEL was hardened with `f64::total_cmp` and rejection of non-finite alpha (D-010 QA). The chunked generate-and-partition functions are called only from the helpers in `merge/helpers.rs` and from tests.
- **Not wired:** on `coordinator` and `local`, `--chunk-size` and `--streaming-strategy` are stored in `GridConfig`, and no production grid or coordinator code reads them.
