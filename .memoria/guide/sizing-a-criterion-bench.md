---
type: guide
description: "Size each Criterion bench case so that one iteration takes 10 µs to 10 ms, using two small sizes per generator and no new dependency."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L67-L79" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:14Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Criteria set for `relativist-core/benches/benchmarks.rs`:

- One iteration lasts between 10 µs and 10 ms.
- Two small sizes per generator, over four generators.
- No new dependency.
- Smoke check: `cargo bench -p relativist-core --bench benchmarks -- --quick` must give 8 real timings, pasted in the PR body.
