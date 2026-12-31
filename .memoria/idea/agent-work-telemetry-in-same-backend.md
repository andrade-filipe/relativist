---
type: idea
description: "Proposed: send coding-agent telemetry to the same LGTM through user-level env (not repo settings) and load eval results into DuckDB."
serve_quando: ["I don't know what my agents cost per day, model or session, or how often their tools fail."]
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L258-L277" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Point Claude Code telemetry (metrics and events; traces in beta) at the LGTM via user-level env, and likewise other harnesses that export OTel. Eval runs: Harbor ATIF/`result.json` → DuckDB. Done when a dashboard shows cost per day/model/session and tool failure rate. Needs approval (user config).
