---
type: idea
description: "The RPI agents got different tools per phase: researcher Glob, Grep, Read, Bash, WebFetch; planner Glob, Grep, Read, Bash; implementer Glob, Grep, Read, Edit, Write, Bash."
serve_quando: ["You are defining research, planning and implementation subagents and need to decide which tools each one gets."]
sources: [{ resource: "90037db:.claude/agents/implementer.md#L1-L6" }, { resource: "90037db:.claude/agents/planner.md#L1-L6" }, { resource: "90037db:.claude/agents/researcher.md#L1-L6" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:37Z" }
---
- proven-by: [check](../fonte/conferencia.md)

RPI was the mandatory way of working until 2026-12; it no longer is mandatory, and the agent design remains reusable.

| Agent | Phase | Tools | Contract |
|---|---|---|---|
| `researcher` | 1 | Glob, Grep, Read, Bash, WebFetch | Invoked first with the high-level goal; researches code and docs exhaustively and produces a dense, evidence-backed `RESEARCH.md`; does not plan or implement |
| `planner` | 2 | Glob, Grep, Read, Bash | Fresh context; turns `docs/rpi/RESEARCH.md` into a surgical, verifiable `docs/rpi/PLAN.md`; does not edit code |
| `implementer` | 3 | Glob, Grep, Read, Edit, Write, Bash | Fresh context; executes `PLAN.md` exactly, writes code and tests, runs the full verification suite; the only RPI agent that edits code |

Only the implementer is granted `Edit` and `Write`. Only the researcher is granted `WebFetch`.
