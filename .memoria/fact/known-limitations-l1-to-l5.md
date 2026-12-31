---
type: fact
description: "Listed as open for v2: no shared-memory break-even, single-coordinator star, church exp readback failure. The round-robin-only entry (L3) is historical: a Fennel streaming strategy exists, though grid runs do not use it yet."
sources: [{ resource: "90037db:docs/benchmarks/limitations.md#L12-L59" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:31Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:53Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Source doc is titled L1–L7 and dated 2026-06-26; it cites `docs/PHASE1-FINDINGS.md` and `docs/PHASE2-FINDINGS.md` for the history, and those files now sit in `docs/_archive/benchmarks-historical/historical_v1/`. L2 and L6 are resolved (own notes).

- **L1, open:** distribution overhead exceeds parallel gain in every in-process configuration tested. Break-even is expected only on separate networked machines (Phase 3 LAN). `docs/roadmap.md` §2.40: c_o/c_r ≈ 2.2 observed, needs < 0.50 for w=2.
- **L3, historical entry:** the doc lists round-robin partitioning only, no topology-aware partitioning (ROADMAP 2.4+). Since then `FennelStreamingStrategy` was added (`relativist-core/src/partition/streaming.rs`), and `coordinator` and `local` accept `--streaming-strategy fennel` (`config.rs`). The flag only fills `GridConfig`: outside tests nothing builds the strategy from it, and both commands still partition with `ContiguousIdStrategy`, the only one `--strategy` accepts (under the name `round-robin`).
- **L4, open:** star topology, single coordinator; scaling bounded by its merge bandwidth. Tree/ring/gossip in ROADMAP 2.30+.
- **L5, open:** `church exp` results do not decode back to integers because of cyclic DUP sharing. The reduction is correct (valid normal form); the limit is the decoder (`decode_shared_chain`). `docs/specs/SPEC-14-encoding.md`.
