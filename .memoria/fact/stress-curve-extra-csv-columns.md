---
type: fact
description: "D-014 appends three columns (30–32) to the 29-column detail.csv, 32 in total, which older readers ignore; `vmrss_peak_mb` does not replace `peak_memory_during_construction`, and both vmrss columns are always written as 0."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/stress-curve.md#L66-L147" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:12:09Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:09Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Appended after the SPEC-09 R39a schema. Readers of `v1_local_baseline`, `v1_stress` and `v2_post_d012_baseline_2026-05-05` ignore trailing columns (csv crate convention), so this is forward-compatible by design.

- 30 `vmrss_peak_mb` (f64, MiB): designed as `MemoryProbe::peak_bytes()` at end of rep.
- 31 `vmrss_current_end_mb` (f64, MiB): designed as `MemoryProbe::current_bytes()` at end of rep.
- 32 `stop_reason`: `""` for normal reps; `WallTimeExceeded`, `MemoryExceeded` or `Oom` when `StopRule::check` fires. The Rust dispatch (`relativist-core/src/commands.rs`) writes it on the last row of the N that tripped the rule; the orchestrator emits no separate sentinel row.

Columns 30 and 31 are not filled in: `relativist-core/src/bench/suite.rs` sets both to `0.0` and nothing overwrites them. The probe's peak is used only for the StopRule memory check.

A fourth column, `cv_above_gate` (bool, stddev/mean > 0.05), was planned as column 33 and removed by TASK-0720 BUG-006. `docs/benchmarks/campaigns/stress-curve.md` §4 still lists it; `bench/csv.rs` and `tests/d014_csv_schema_roundtrip.rs` fix the schema at 32 columns.

The SPEC-09 R18a column `peak_memory_during_construction` stays: it is sampled at construction-complete, not end of rep, and answers a different question.
