---
type: fact
description: "Partly out of date, open the note: The open-source-readiness audit pack (v1.0.0, status draft) keeps each run in review-state/round-<N>/, with four reviewer files named dim1-docs, dim2-license, dim3-secrets and dim4-security-ci (.yaml)."
sources: [{ resource: "90037db:.claude/open-source-readiness/glue/reviewer-dispatch-template.md#L60-L74" }, { resource: "90037db:.claude/open-source-readiness/manifest.md#L1-L16" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The run layout survives only as design knowledge, because the `.claude/open-source-readiness/` pack folder is gone and `.claude/` holds only `settings.json` (.claude/settings.json).

Pack folder: `.claude/open-source-readiness/`. Manifest: `version: "1.0.0"`, `status: draft`, `tier: workflow`, `task_class: mixed`, `orchestration_substrate: runtime`, `targets_scenarios: []`.

```
review-state/
  round-<N>/
    orchestrator-trace.jsonl        # orchestrator step log
    reviewer-outputs/
      dim1-docs.yaml                # docs-readiness-reviewer output
      dim2-license.yaml             # license-readiness-reviewer output
      dim3-secrets.yaml             # secrets-git-reviewer output
      dim4-security-ci.yaml         # security-ci-reviewer output
    triage-report.yaml              # readiness-aggregator output
    remediation-summary.yaml        # readiness-remediator output (after human approval)
```
