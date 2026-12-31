---
type: idea
description: "Against bincode, zero-copy should lower compute time, keep network equal or slightly higher and merge equal; below 100 KB per partition the gain may be noise (CV ~5–9%)."
serve_quando: ["I turned on zero-copy and need to know which timings should change, and whether the gain is just noise"]
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L527-L549" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:31Z" }
---
- proven-by: [check](../fonte/conferencia.md)

These are expectations for the same `(bench, size, workers)`, not measurements.

| Component | Expected for Axis 2 | Why |
|---|---|---|
| `compute_time_secs` | lower (the source annotates "~0.0-0.1x") | rkyv removes deserialize CPU |
| `network_time_secs` | equal or slightly higher | archive is larger than bincode; LZ4 closes the gap |
| `merge_time_secs` | equal | merge does not touch rkyv |
| `wall_clock_secs` | lower on large nets (>1 MB) | where deserialization dominated |

With small partitions (<100 KB) the gain is marginal and may sit inside the noise; say so in the manifest.
