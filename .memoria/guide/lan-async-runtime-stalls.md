---
type: guide
description: "Across machines: \"Cannot block\" panics are a v2-pre bug, Task::abort errors mean a worker read timeout, idle workers with a stuck coordinator mean pull dispatch lacks RequestWork (version mismatch)."
serve_quando: ["workers hang on connect or register, or the coordinator stalls or drops mid-round across real machines"]
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L624-L655" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:15Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Symptom | Cause | Fix |
|---|---|---|
| `thread 'tokio-runtime-worker' panicked at 'Cannot block...'` | spawn_blocking inside async out of context; a v2-pre bug | Use the release binary |
| `Task::abort` errors in logs | Worker timeout during TCP read | Raise the coordinator's `collect_timeout` (SPEC-06 R30); check for a saturated link with `iperf3` |
| Workers idle, coordinator does not advance | Pull dispatch without `RequestWork` | Check PROTOCOL_VERSION on both sides |

The source says to check `PROTOCOL_VERSION ≥ 5`, but the version table in `docs/reference/file-formats.md` puts `RequestWork` at version 6. Require at least 6 (current is 7).
