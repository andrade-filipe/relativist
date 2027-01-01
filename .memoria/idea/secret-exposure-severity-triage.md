---
type: idea
description: "Any secret in tree or history, or a non-empty tracked .env-style file, is CRITICAL: rotate the credential immediately, then purge history with git filter-repo or BFG before the branch goes public."
serve_quando: ["A credential may have been committed, or a private branch is about to become public, and I must decide how serious it is and what to do first."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/secrets-git-reviewer.md#L1-L29,L60-L117" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:16Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:00Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Severity | Condition |
|---|---|
| CRITICAL | Any secret in the working tree or history (any branch); any tracked `.env`-style file with content |
| HIGH | No `.gitignore`, or it lacks the `.env` exclusion; no secret-scan hook |
| MEDIUM | `.gitignore` lacks build output or OS patterns; hook config without a secret scanner |
| LOW | Secret hook present but not pinned to a version |
| INFO | No secrets, full exclusions, secret hook installed |

First rotate the exposed credential, then rewrite history to purge the blob before publishing.

## Recording an audit
The reviewer writes YAML to the orchestrator's path:
- **Header:** `dimension`, `repo_path`, `reviewer: secrets-git-reviewer`, `skills_used`, `timestamp` (ISO 8601).
- **`findings[]`, one per check:** `id` (`dim3-001`), `surface` (e.g. `git-history`), `check` (e.g. `no-secrets-in-history`), `result` (PASS/FAIL/PARTIAL), `severity`, `detail` (commit hash and matched pattern), `remediation`, `cited_reviewer`, `source_ref`.
- **`summary`:** `total_checks`, `pass`, `fail`, `partial`, `critical_count`, `high_count`, `secrets_found_in_tree`, `secrets_found_in_history`.

## Reviewer design
It runs isolated from other reviewers, receiving only the repo path and its prompt, read and scan only, with five tools: `list_directory`, `read_file`, `grep_repo`, `run_command` (`git log --all --oneline`, and a secret-scan CLI if available) and `invoke_skill`. It stops when the fixed checklist is done or the step budget (10) is spent. Its bias, set in the opening section of `.claude/open-source-readiness/agents/secrets-git-reviewer.md` ("Your archetype bias", before the checklist): find every reachable credential and every configuration gap that would allow a future leak.

- **Context and runtime:** `select_strategy: task-scoped-injection`, `compress_policy: none-bounded-task`, `isolate_mechanism: none-single-thread`, `write_substrate: filesystem`, `trace_substrate: filesystem`.
- **Failure handling:** `escalation_target: halt-and-report`, `bypass_audit_path: log-and-halt`, `approval_mechanism: request-human-approval-pattern`, `irreversible_action_class_list: []`.
- **Replay:** the output YAML is the trace (`trace-driven-eval-rerun`).
- **Constants honored:** `context-curation-discipline`, `bounded-tool-surface`, `minimal-sufficient-context`, `observable-agent-traces`, `deterministic-outer-loop`.
