---
id: decision/construction-memory-measurement
type: decision
title: Measuring the memory of streaming and sparse construction
aliases: [SPEC-09/R18a, SPEC-09/R18b, SPEC-09/R18c, SPEC-09/R18d, SPEC-09/R18e, SPEC-09/R18f, SPEC-09/R18g, SPEC-09/R29a, SPEC-09/R29b, SPEC-09/R29c]
modules: [relativist-core/src/bench/memory.rs, relativist-core/src/bench/suite.rs]
verified_by: []
depends_on: [concept/benchmark-suite]
status: current
---

**Context.** Opt-in paths (`--chunk-size`, `--representation sparse`; default eager and dense) claim to save memory. One peak taken
after reduction mixes construction with reduction.

**Outcome.** The detail CSV keeps separate columns: peak after construction and after reduction (the difference is what came
after construction: the reduction and, for streamed or sparse inputs, the eager net built to check them), agents built, a live-agent watermark, representation, chunk size and recycle policy. The watermark is the largest
start-of-round count in a grid row and the count at the end in a sequential row. The construction sample is taken once the input
net is whole: the bench assembles streamed chunks into one net before reducing, so these columns do not show a bound set by the
chunk size. A forward reference may wait `--max-pending-lifetime` chunks (default 16) before the run fails. Sparse construction
exists only for `dual_tree`; chunked plus sparse is refused, as is chunk 0. The peak is Linux `VmHWM` (blank in the CSV where
unavailable), a process-lifetime maximum: a later row inherits the peak of an earlier one, so compare memory across fresh processes,
with `--warmup 0`: a warmup builds and reduces an eager net before the construction sample.

Acceptance gates, for post-processing (the binary enforces neither): streaming keeps the construction peak within a 2x envelope
across input sizes 1x, 2x and 4x at a fixed chunk size; the eager path stays within the old baseline's confidence band and 10% of
its memory.

**Rejected: "sparse peaks under 80% of dense" (withdrawn, #85).** It can not hold on `dual_tree`: a dense slot is 32 bytes, a live
agent with three connected ports is 64 bytes in the maps, and that workload removes no agent, so the sparse form is about 2.3 times
larger at depth 12. The peak is also read after conversion to dense. For such agents dense is smaller below 2.5 arena slots per live
agent and sparse above 4.4; in between it depends on map fill. Maps do not shrink on removal.
