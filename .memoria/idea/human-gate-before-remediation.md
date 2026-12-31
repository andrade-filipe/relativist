---
type: idea
description: "No fix runs until a person types approval of the triage report; no answer means wait, \"no\" or a missing approval tool means halt and hand over the report."
serve_quando: ["Agents found problems and will change files, and I do not want anything changed without my approval."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/readiness-orchestrator.md#L27-L73,L74-L112" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:57Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- After aggregation, emit `request-human-approval` with the `triage-report.yaml` path, the critical/high/medium/low counts and the question "Approve remediation of all CRITICAL and HIGH items? (yes / yes-all / no / partial: [item-ids])".
- Do not proceed without a typed response. On `no`, halt and output only the report path.
- Authorizing `readiness-remediator` is the orchestrator's only irreversible action, enforced by `request-human-approval-pattern` (a tool call to the harness). Fallback `log-and-halt`: without the tool, halt and surface the report path for manual action.
- The remediator gets only approved items, asks its own approval for each file write, and on completion the orchestrator writes `review-state/round-<N>/remediation-summary.yaml`.
