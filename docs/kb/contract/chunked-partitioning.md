---
id: contract/chunked-partitioning
type: contract
title: Chunked generation and partitioning
aliases: [SPEC-21/R1, SPEC-21/R2, SPEC-21/R3, SPEC-21/R9, SPEC-21/R4, SPEC-21/R5, SPEC-21/R6, SPEC-21/R8, SPEC-21/R25, SPEC-21/R7, SPEC-21/R10, SPEC-21/R11, SPEC-21/R12, SPEC-21/R13, SPEC-21/R14, SPEC-21/R16, SPEC-21/R15, SPEC-21/R17, SPEC-21/R18, SPEC-21/R19, SPEC-21/R22, SPEC-21/R23, SPEC-21/R24, SPEC-21/R26, SPEC-21/R27, SPEC-21/R28, SPEC-21/R29, SPEC-21/R29b, SPEC-21/R37g]
modules: [relativist-core/src/partition/streaming.rs, relativist-core/src/bench/suite.rs]
verified_by:
  - relativist-core/tests/spec21_t6_streaming_vs_batch.rs::t6_01_ep_annihilation_streaming_isomorphic_to_batch
  - relativist-core/tests/spec21_t6_streaming_vs_batch.rs::t6_02_dual_tree_streaming_isomorphic_to_batch
  - relativist-core/tests/spec21_t6_streaming_vs_batch.rs::t6_03_r26_short_circuit_path_isomorphic_to_batch
  - relativist-core/tests/spec21_t8_chunk_size_independence.rs::t8_01_chunk_size_independence_ep_annihilation_4_workers
  - relativist-core/src/partition/streaming.rs::pending_store_non_empty_returns_error
  - relativist-core/src/partition/streaming.rs::qa_d010_009_pending_connection_expires_on_lifetime_breach
  - relativist-core/src/partition/streaming.rs::qa_d010_004_border_id_counter_avoids_freeport_collision
  - relativist-core/src/partition/streaming.rs::determinism_repeated_invocation
  - relativist-core/src/partition/streaming.rs::finalize_dense_rejection_above_threshold
  - relativist-core/src/partition/streaming.rs::c1_complete_coverage_fennel
depends_on: [contract/partition-split, concept/partition-model, decision/sparse-build-above-threshold]
status: current
---

**Why:** `split` needs the whole net in memory. Streaming takes bounded batches, assigns each agent on arrival and keeps per-worker
accumulators. Memory stays O(total agents), since workers' agents must live somewhere; what disappears is the full dense net next
to the plan (removing O(agents) would take dispatching during generation, or recipes; neither is built). It is correct because
C1-C3 ([[invariant/partition-conditions]]) constrain the output partitions, not how they were built; reducibility is local, and by
confluence strategy quality changes cost, never the result.

**What runs.** A library pipeline, `generate_and_partition_chunked*`, and `bench --chunk-size`, which only *builds* the input net
from the stream and then runs the ordinary grid on the full net. The `coordinator` and `local` flags `--chunk-size`,
`--streaming-strategy` and `--dispatch-mode` are accepted and do not change how those commands partition
([[decision/pull-dispatch-not-wired]]).

Promises of the pipeline:

- One batch in flight. A wire to an agent not yet emitted is kept in a store of `Pending` wires and installed when
  the target arrives. The store must be empty when the stream ends: a leftover means the generator has a bug.
- The chunked path returns errors for `num_workers == 0`, a target never emitted and a pending wire older than
  `max_pending_lifetime` batches, which keeps a bad generator from growing the store without bound. `GridConfig` and `bench` default
  to 16; `u32::MAX` disables it, as the shorter entry points do. `dual_tree` wires children to parents emitted much later, so small
  chunks on a deep tree exceed 16: raise the limit.
- Border ids start at 0 (there is no net to scan) and skip the interface free-port ids already seen, so a generator declares its
  interface in the first batch. `split` numbers them
  differently: compare results by isomorphism, not byte equality.
- Id ranges are not those of `split` either; the code is the reference.
- `chunk_size == u32::MAX` means no chunking: collect the stream and call `split`. The configured default is 10,000 agents, an
  uncalibrated placeholder.
- A generator's ids increase across batches. That is a promise of generation only; workers recycle ids afterwards
  ([[concept/agent-id-allocation]]).
- An accumulator is sparse and converts to dense at the end; if `max id + 1 > 4 x live agents` it returns
  `DenseAllocationExceedsThreshold`.

Strategies: round-robin (default, agent k to worker k mod n) and Fennel (most already-assigned neighbours minus
`alpha x` load, `alpha` default 1.0, must be finite). Fennel counts only resolved wires to earlier batches and needs a map of every
assignment (about 8 bytes per agent, against about 64 for the net). The literature's `alpha = sqrt(k) |E| / |V|^2` was not used: it
needs the totals, which a stream does not have. Both are deterministic. Only `ep_annihilation` and `dual_tree` have their own
streams, and `dual_tree` builds all its batches up front. Other benchmarks emit the finished net as one batch, which saves no memory;
that default exists so that streaming did not force a change on every benchmark.
