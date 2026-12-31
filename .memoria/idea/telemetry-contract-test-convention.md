---
type: idea
description: "Proposed convention: one stably named span per phase, typed fields, correlation ids, structured logs and a contract test that fails if telemetry disappears."
serve_quando: ["Instrumentation keeps silently disappearing or logs from different processes cannot be joined."]
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L258-L277" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

One span per phase with stable `snake_case` names, typed fields, correlation ids (`run_id`, `round`, `worker_id`), structured logs, and a contract test that fails if the expected telemetry disappears.
