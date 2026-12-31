---
type: fact
description: "On 2026-12-17 observability was scaffold only, the default log filter hid `info!` (wrong crate name, since fixed) and CI had no performance benchmark (still none, though a Criterion suite now exists)."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L64-L92" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:26Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Found on 2026-12-17, checked against `develop` of 2026-12-26:

- No spans, metrics server not wired (`--metrics-port` commented), `otel` feature has no code. Still so.
- **Bug, since fixed:** the default log filter targeted `relativist::*` but the crate is `relativist_core` (`observability/tracing_init.rs:20` at the time). `DEFAULT_LOG_FILTER` now targets `relativist_core::*`.
- No perf benchmark in CI, still so. `benches/benchmarks.rs` was a 10-line placeholder; `relativist-core/benches/benchmarks.rs` is now a Criterion suite that times `reduce_all` over four generators (`dual_tree`, `mixed_net`, `ep_annihilation`, `erasure_propagation`). The full bench suite is in `src/bench/`.
