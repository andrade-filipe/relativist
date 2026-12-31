---
type: idea
description: "Full per-agent lazy generation is unimplemented; D-010's chunk pull (RequestWork/NoMoreWork), the middle ground, is defined but not wired into the running coordinator and worker."
serve_quando: ["\"I want agents generated only when a worker needs them, not pushed up front.\""]
sources: [{ resource: "90037db:docs/roadmap.md#L164-L196" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:14Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:50Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Roadmap 2.36, partial.

D-010 shipped the types of a pull-dispatch FSM, with wire variants `RequestWork`/`NoMoreWork` (`PROTOCOL_VERSION` 5→6). The design is that workers pull chunks instead of being pushed. It is not wired: no production code sends those messages or builds `PullCoordinatorContext` or `WorkerPullContext` (only tests do), so the running coordinator still pushes partitions. Compute-as-you-go generation per agent is not implemented.
