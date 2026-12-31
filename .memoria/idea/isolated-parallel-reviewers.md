---
type: idea
description: "Audit with parallel subagents that each get only the repo path, own checklist and output path, persist YAML, and aggregate only after all have finished."
serve_quando: ["I want several agents to audit the same thing without one's findings biasing the others."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/readiness-orchestrator.md#L27-L73,L74-L112" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:57Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Each reviewer is an independent subagent with its own context. No reviewer sees another's findings before emitting its own; no prior-round findings or aggregator schema is injected.
- Init: take the repo path, create `review-state/round-<N>/` (next free N), log `{step: init, status: started}` in `review-state/round-<N>/orchestrator-trace.jsonl`.
- Reviewer outputs:

| Reviewer | Output |
|---|---|
| `docs-readiness-reviewer` | `review-state/round-<N>/reviewer-outputs/dim1-docs.yaml` |
| `license-readiness-reviewer` | `review-state/round-<N>/reviewer-outputs/dim2-license.yaml` |
| `secrets-git-reviewer` | `review-state/round-<N>/reviewer-outputs/dim3-secrets.yaml` |
| `security-ci-reviewer` | `review-state/round-<N>/reviewer-outputs/dim4-security-ci.yaml` |

- Phases are serial: all four outputs written, then `readiness-aggregator` writes `triage-report.yaml`; check it against `glue/triage-schema.yaml` before going on.
- Every output and step is persisted before the next, so an interrupted run resumes from the last completed reviewer output.
- The orchestrator collects structured YAML, not conversation histories, reading only the files it needs. Fixed step budget of 12, so no context compression (`none-bounded-task`); isolation is `subagent-with-summary-handoff`.
- Trace schema `{step, event_type, reviewer_id, status, timestamp, detail?}`; replay (`trace-driven-eval-rerun`) feeds the state machine step by step for regression or debugging.
- Tools (5): `list_directory`, `read_file`, `write_file`, `invoke_agent`, `request_human_approval`.
- Declared constants: `context-curation-discipline`, `human-approval-on-irreversible-actions`, `observable-agent-traces`, `deterministic-outer-loop` (termination predicate and step budget, harness controls the loop), `bounded-tool-surface`, `minimal-sufficient-context`.
