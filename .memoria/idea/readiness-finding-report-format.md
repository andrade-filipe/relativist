---
type: idea
description: "Each readiness reviewer emits YAML with one finding per checklist item, passes included (result, severity, remediation, source ref), plus summary counts, using no write access."
serve_quando: ["I am running several independent audits of a repo and need their findings to be comparable and mergeable."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/docs-readiness-reviewer.md#L27-L82,L83-L104" }, { resource: "90037db:.claude/open-source-readiness/agents/license-readiness-reviewer.md#L29-L88,L89-L111" }, { resource: "90037db:.claude/open-source-readiness/agents/security-ci-reviewer.md#L31-L60,L61-L121" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Written to the orchestrator-provided path.

- Header: `dimension` ("Dim 1 — Essential Docs", "Dim 2 — License & Attribution", "Dim 4 — Security & CI/Governance"), `repo_path`, `reviewer`, `timestamp` (ISO 8601); `skill_used` (dim 2) or `skills_used` (dim 4).
- `findings[]`: one entry per checklist item, so passing items are reported too, not only gaps. Fields: `id` (`dim1-001`), `surface`, `check`, `result` (PASS/FAIL/PARTIAL), `severity` (CRITICAL/HIGH/MEDIUM/LOW/INFO), `detail`, `remediation` (specific file + content), `cited_reviewer`, `source_ref` (e.g. "REF-0202 readme-four-question-structure").
- `summary`: `total_checks`, `pass`, `fail`, `partial`, `critical_count`, `high_count`; dim 2 adds `spdx_header_coverage_pct` (0-100).

Bounds: no reviewer sees another's findings, and each is told to reward finding gaps, not approving the status quo.
- Tools: `list_directory`, `read_file`, `grep_repo`; dims 2 and 4 add `invoke_skill`. No write access.
- Constants: `context-curation-discipline` (only repo path + prompt), `bounded-tool-surface`, `minimal-sufficient-context` (only checklist files), `observable-agent-traces`, `deterministic-outer-loop` (fixed checklist; ends when all items are evaluated or budget is exhausted).
