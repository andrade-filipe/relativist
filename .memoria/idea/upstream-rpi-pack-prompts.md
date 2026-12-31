---
type: idea
description: "The upstream pack in .claude/rpi-pipeline/ defines generic researcher, planner and implementer prompts that hand off through RESEARCH.md and PLAN.md with a mandatory session reset."
serve_quando: ["Someone needs a project-neutral three-stage research, plan, implement agent design to adapt to another repository."]
sources: [{ resource: "90037db:.claude/rpi-pipeline/agents/implementer-agent.md#L1-L7,L8-L25" }, { resource: "90037db:.claude/rpi-pipeline/agents/planner-agent.md#L1-L7,L8-L35" }, { resource: "90037db:.claude/rpi-pipeline/agents/researcher-agent.md#L1-L7,L8-L34" }, { resource: "90037db:.claude/rpi-pipeline/glue/README.md#L1-L25" }, { resource: "90037db:.claude/rpi-pipeline/manifest.md#L1-L15" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:13Z" }
---
- proven-by: [check](../fonte/conferencia.md)

RPI was the mandatory way of working in this repository until 2026-12; that requirement was retired, and the pipeline is now a technique to use when it helps.

Members: `researcher-agent`, `planner-agent`, `implementer-agent`; no member skills; `orchestration_substrate: filesystem`; `tier: workflow`.

| Agent | task_class | targets_scenarios | Constants named |
|---|---|---|---|
| researcher | research-breadth-coherent | factual-qa-with-source-citation | `minimal-sufficient-context`, `deterministic-outer-loop` |
| planner | decision-coherent | structured-output-compliance | `complexity-is-incremental`, `human-approval-on-irreversible-actions` |
| implementer | decision-coherent | structured-output-compliance | `preserve-failure-clear-redundancy`, `typed-tool-contracts-with-feedback-loop` |

- **Researcher:** every finding backed by a file path or snippet actually read; no planning. `RESEARCH.md` sections: Query/Goal, Impacted Files, Symbols & Logic, Dependencies, Findings & Risks.
- **Planner:** re-research only on a critical gap; no code changes. `PLAN.md` sections: Context, Implementation Steps (numbered, atomic), Modified Files, Verification Strategy, Rollback Plan.
- **Implementer:** follow the plan exactly; if it is flawed, stop and report. Edits with `replace` and `write_file`; verification is mandatory; no commit unless the plan or user says so; ends with a summary of changes and results.
- **Transitions:** each phase writes its file, then invokes the reset command (the workflow pattern's `phase_boundary_command`); the harness loads that file and dispatches the next agent. The reset is mandatory to clear earlier noise, focus on one input artifact, and limit rule-skipping and "Dumb Zone" degradation.
