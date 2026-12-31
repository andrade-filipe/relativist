---
type: guide
description: "To tell a ~10% difference between builds from drift, alternate the two binaries rep by rep on the same machine and report median and mean over several passes."
serve_quando: ["two builds differ by about ten percent and I cannot tell regression from machine noise"]
sources: [{ resource: "90037db:docs/benchmarks/d011-perf-fix-verification-2026-05-04.md#L12-L82" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:43Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Run block A then block B and any thermal or background-load drift lands on one binary. Alternating A/B per rep cancels it, so treat the interleaved pass as canonical.

Setup used for D-011:
- `relativist local --workers=2 -i <ep_con 5M>`, in-process (no Docker, TCP or `samply`), same machine and conditions.
- `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only cargo build --release -p relativist-cli`.
- Three passes: 3 reps in blocks, 5 reps in blocks, 5 reps interleaved.
- When binary formats are not cross-readable, give each binary its own file of the same semantic workload, so the reduction work is identical.
