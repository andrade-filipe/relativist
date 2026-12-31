---
type: idea
description: "A repair agent that applies audit findings runs single-threaded, sees only the triage report and approved items, gets human approval before every write or command, and logs each item to remediation-summary.yaml."
serve_quando: ["An audit produced a list of gaps and an agent should fix them without making any change nobody approved."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/readiness-remediator.md#L1-L33,L138-L160" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:57Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Can generate or repair: LICENSE, README, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY.md, .gitignore, issue/PR templates, pre-commit config, GOVERNANCE.md.

**Approval**
- Irreversible action classes: `filesystem-file-write`, `git-history-rewrite`, `secret-rotation`, `branch-protection-rule-change`.
- Mechanism `request-human-approval-pattern`; bypass path `log-and-halt`.
- Git history rewrite needs two approvals (preview, then confirm).

**Context**
- Select `task-scoped-injection`: only the triage report and the operator-approved item list, never reviewer output files. Reads only that report and the files it is about to fix.
- Compress `boundary-summarization`: after each approved action, summarize it and drop the draft content.
- Isolate `none-single-thread`: no sub-dispatch. Write to `review-state/round-<N>/`.

**Tools (4, no web)**
- `read_file`: triage report, and existing files before drafting replacements.
- `write_file`: only after approval.
- `run_command`: git history rewrite only, after two-step approval.
- `request_human_approval`: before every write or command.

**Loop and trace**
- Approved items in sequence; `step_budget: 30`; stops on `all_approved_items_remediated || human_halt_signal || step_count >= step_budget`; escalation `halt-and-report`.
- Trace `review-state/round-N/remediation-summary.yaml`: `{item_id, action, status, approval_record, timestamp}`; it is the primary trace and drives replay (`trace-driven-eval-rerun`).
