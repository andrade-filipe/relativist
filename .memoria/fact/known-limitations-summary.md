---
type: fact
description: "No break-even in-process, grid runs split by contiguous ID (topology-aware FENNEL exists but no run path uses it yet), single star coordinator, terminating nets only, and no readback of Church exponentials."
sources: [{ resource: "90037db:README.md#L139-L192" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:38Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:23:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The full list, L1-L7 with status and remediation, is in `docs/benchmarks/limitations.md`.

1. No break-even on local shared memory: distribution overhead exceeds the parallel gain in-process. Break-even is expected on network-separated machines (Phase 3 LAN).
2. Grid runs do not use topology-aware partitioning yet. The static split uses `ContiguousIdStrategy` (contiguous ID ranges, ignores topology), which is what `--strategy round-robin` selects. The README and L3 in `docs/benchmarks/limitations.md` still say "round-robin partitioning only" and leave topology-aware partitioning to v2; that text is stale, because v2 already has `FennelStreamingStrategy` (`relativist-core/src/partition/streaming.rs`), a neighbor-aware streaming heuristic. `--streaming-strategy fennel` is accepted by `coordinator` and `local` and stored in `GridConfig`, but as of 2026-12-26 no run path reads that field: only tests build the strategy from it.
3. Single coordinator, star topology: scalability is limited by coordinator merge bandwidth.
4. Non-terminating nets are out of scope (premise P6).
5. Church exponential results cannot be decoded back to integers (DUP cycle limitation).
