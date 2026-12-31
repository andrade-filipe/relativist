---
type: idea
description: "Fix license and doc gaps by drafting first and writing only after explicit human approval of each file write or git operation."
serve_quando: ["I am about to open a repository to the public and its license, NOTICE or contribution files are missing or incomplete."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/readiness-remediator.md#L34-L72" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Invariant (`human-approval-on-irreversible-actions`): file creation and modification, git history rewrite and secret rotation never happen without a typed approval, requested through `request-human-approval-pattern` (a typed tool call to the harness). Draft, surface, apply only on confirmation.

Inputs: `review-state/round-<N>/triage-report.yaml`, the operator-approved item list (orchestrator phase 4 response), target repo path.

No LICENSE (dim 2):
1. Take reciprocity intent from CONTRIBUTING or README; ask if unclear.
2. Draft the verbatim text (MIT / Apache 2.0 / GPL-3.0 / AGPL-3.0).
3. Ask "I will create `LICENSE` with [license-name] verbatim text. Confirm? (yes / no / change-license-to: X)"; write on yes.
4. Draft the SPDX header template; inject in batch only after a separate approval.

Apache 2.0 without NOTICE: draft it with copyright holder attribution; write on yes.

Docs (dim 1: README structure, CONTRIBUTING, CODE_OF_CONDUCT, GOVERNANCE.md):
1. Draft the full file from the templates in research/concepts/open-source-readiness.md §Dim 1 remediation actions.
2. If the file exists but is incomplete, patch only the missing sections.
3. Ask "I will [create/patch] `<filename>` with [brief description]. Confirm? (yes / no / edit-first)".
4. On edit-first: open in an editor if the harness supports it, else emit the draft for copy-paste.
