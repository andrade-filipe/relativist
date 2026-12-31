---
type: fact
description: "Library in relativist-core/src/, binary in relativist-cli/, tooling in xtask/; pure core net←reduction←partition←merge, async protocol/security under coordinator/worker."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L40-L105" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:37Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Layer | Modules |
|---|---|
| Core: pure, no async, no I/O | `net` ← `reduction` ← `partition` ← `merge` |
| Network, async | `protocol`, `security`, then `coordinator` and `worker` on top |
| Around them | `encoding`, `io`, `config`, `commands`, `observability`, `bench`, `error` |

The arrows are the only allowed direction. Full map: `docs/architecture/modules.md`.
