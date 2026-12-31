---
type: rule
description: "Application code logs only through tracing (no println!/log), and observability::init_tracing is called exactly once or it panics."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L81-L159" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- All application code logs through `tracing` only (no `println!`/`log`).
- Backends attach as subscriber layers at startup.
- Call `observability::init_tracing` exactly once; a second call panics.
