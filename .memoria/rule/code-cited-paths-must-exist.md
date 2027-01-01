---
type: rule
description: "The 2026-06-26 docs design planned a one-time fix of 8 stale source refs, mostly `.rs` comments still pointing at the old `docs/next-steps.md` path."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-26-llm-native-documentation-design.md#L104-L152" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The code map found 8, to be fixed by that design:
- `docs/next-steps.md` → `docs/_archive/next-steps.md` (the historical file with the BLOCKERs) in `error.rs:137`, `partition/helpers.rs:448,483`, `partition/streaming.rs:811`, `protocol/coordinator.rs:1312,1383`.
- `merge/grid.rs:846`: reword the comment naming `task-splitter` (retired SDD agent).
- `bench/suite.rs:493`: `scripts/bench_docker_v2.sh` → `reproduce_article/scripts/...`.
