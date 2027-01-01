---
type: decision
description: "Upstream tooling adopted: GitHub Issues and Projects, issue forms with intake, gh ≥ 2.108 with read-only-by-default GitHub MCP, and label-sync, sync-project and digest."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L523-L562" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Status words in the design: **adopt** (in the plan), **keep** (already in the repo), **deferred** (with a trigger in §7.11), **cut**. Licenses come from research notes and the tool catalog; re-check each when adopted.

| Tool | For | License | Where | Wave |
|---|---|---|---|---|
| GitHub Issues (types, fields, sub-issues, dependencies) | every piece of work, with Definition of Ready | GitHub, free | repo | W1 |
| GitHub Projects (user-level "All" + public "Relativist Roadmap") | one view of all projects, filters, insights | GitHub, free | account | W1 |
| Issue forms + `intake` workflow (draft in `.github`) | assumptions register, runnable acceptance, blocks agents | own thin glue | PR/issue events | W1 |
| `gh` ≥ 2.108 + GitHub MCP server (read-only by default) | agents read/write issues and the Project | MIT | agent sessions | W1/W5 |
| `label-sync`, `sync-project`, `digest` workflows | labels, Project membership, daily digest without LLM | own thin glue | `.github`, scheduled | W1/W5 |

All are **adopt**.
