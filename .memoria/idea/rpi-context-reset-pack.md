---
type: idea
description: "Against context bloat, split a task into Research, Plan and Implement agents that reset the session between phases and hand off through RESEARCH.md and PLAN.md."
serve_quando: ["a task is too large for one session and the agent loses track or gets worse as the context fills"]
sources: [{ resource: "90037db:.claude/rpi-pipeline/manifest.md#L16-L46" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:13Z" }
---
- proven-by: [check](../fonte/conferencia.md)

For complex tasks at risk of context bloat and "Dumb Zone" degradation. Three serial phases, with a mandatory session reset between agent invocations:

1. `researcher-agent` (research-breadth-coherent): exhaustive codebase and dependency mapping, writes `RESEARCH.md`.
2. `planner-agent` (decision-coherent): reads it, writes a surgical, testable `PLAN.md` with a verification strategy.
3. `implementer-agent` (decision-coherent): executes `PLAN.md`, then verifies (mandatory).

Start by giving `researcher-agent` the high-level goal and follow the phases until the implementation is verified.
