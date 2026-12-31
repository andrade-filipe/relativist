---
type: rule
description: "Do not modify branch v1-feature-complete (tag v0.10.0-bench) or the benchmark evidence in reproduce_article/."
sources: [{ resource: "90037db:CLAUDE.md#L1-L58" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- v1 is frozen on branch `v1-feature-complete` (tag `v0.10.0-bench`). DO NOT modify it. Its inviolable test floor is 690 tests.
- Benchmarks in `reproduce_article/` are frozen evidence. DO NOT modify them.
