---
type: idea
description: "Audit pack run contract: each reviewer writes {dimension, repo_path, findings[], summary}; the orchestrator traces {step, event_type, reviewer_id, status, timestamp}; the aggregator stops once the triage report is written."
serve_quando: ["You are running or rebuilding a multi-agent repository audit and need the output shapes, trace fields and stop conditions of each agent."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/docs-readiness-reviewer.md#L1-L26" }, { resource: "90037db:.claude/open-source-readiness/agents/license-readiness-reviewer.md#L1-L28" }, { resource: "90037db:.claude/open-source-readiness/agents/readiness-aggregator.md#L1-L27" }, { resource: "90037db:.claude/open-source-readiness/agents/readiness-orchestrator.md#L1-L26" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Step budgets, tool surfaces and the orchestrator's termination predicate are in `.claude/open-source-readiness/badges-draft.yaml`; the report schema is in `glue/triage-schema.yaml`.

- **Reviewer output** (`docs-readiness-reviewer`, `license-readiness-reviewer`): a YAML file with `{dimension, repo_path, findings[], summary}`; each finding has a severity and, for docs, a remediation action. Replay: `trace-driven-eval-rerun` over that YAML.
- **Dim 1, Essential Docs:** README, CONTRIBUTING, CODE_OF_CONDUCT, GOVERNANCE and the `docs/` usage path.
- **Dim 2, License & Attribution:** wraps the `license-and-attribution-auditor` skill; covers license selection, canonical application, contributor provenance (DCO/CLA) and pre-relicense history audit.
- **Orchestrator:** dispatches the four reviewers in strict context isolation, all finish before aggregation starts, and the gap report goes to the remediator only after human review. Trace: `review-state/round-N/orchestrator-trace.jsonl` with `{step, event_type, reviewer_id, status, timestamp}`.
- **Aggregator** (`readiness-aggregator`): deduplicates, corroborates and emits one severity-ranked `triage-report.yaml`; pure audit, no file mutations, no approval gate. Stops on `triage_report_written || step_count >= step_budget`.
- **Common:** `escalation_target: halt-and-report`, `approval_mechanism: request-human-approval-pattern`, `bypass_audit_path: log-and-halt`, `select_strategy: task-scoped-injection`, `compress_policy: none-bounded-task`, filesystem substrate.
- **Source:** Context Engineering Framework, MIT; `research/concepts/open-source-readiness.md` (`#dimension-1--essential-docs`, `#dimension-2--license--attribution`) and `framework/workflows/adversarial-review-pipeline-pack.md` (`#aggregator-protocol`).
