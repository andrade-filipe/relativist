---
type: idea
description: "The readiness pack (marked draft) runs four isolated reviewers in a fixed harness loop, aggregates a ranked gap report, and lets a remediator write only with human approval."
serve_quando: ["I want agents to audit a repository and then fix it, without rewriting history or files unapproved"]
sources: [{ resource: "90037db:.claude/open-source-readiness/manifest.md#L58-L109" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:03Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:07Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Status: the pack's front matter (`dot-claude/open-source-readiness/manifest.md`) says `status: draft`.

Flow: target repo path → `readiness-orchestrator` → four dimension reviewers in parallel, isolated → `readiness-aggregator` (severity-ranked gap report) → operator reads it and decides → `readiness-remediator` → remediated repo.

- The remediator needs explicit approval (`request-human-approval-pattern`) for every file write, git history rewrite and secret rotation.
- The outer loop is deterministic: fixed fan-out, finite step budget, termination decided by the harness, not the model.
- Each reviewer has a declared, capped tool set. The manifest says `read_file`, `grep_repo`, `list_directory` only, but the agent files go further: `docs-readiness-reviewer` has just those three, `license-readiness-reviewer` and `security-ci-reviewer` add `invoke_skill`, and `secrets-git-reviewer` adds `invoke_skill` and `run_command` (`git log --all --oneline` and a secret-scan CLI if available).
- The agent files declare no write access for the reviewers, yet tell each one to write its findings to the path the orchestrator gives (`review-state/round-<N>/reviewer-outputs/<dimension>.yaml`); none of them lists `write_file`.
- Reviewer context is repo path, own checklist and archetype prompt, with no conversation history.
- Per-round outputs and triage reports persist in `review-state/round-N/`, with a named replay protocol.

Anti-patterns:
- `shared-context-between-reviewers`: reviewers see peer findings, which collapses finding diversity.
- `aggregator-as-free-form-prose`: a narrative summary instead of structured triage conforming to `glue/triage-schema.yaml` fails.
- `remediator-without-approval-gate`: a file write or history mutation without approval is a security violation under `human-approval-on-irreversible-actions`.
- `single-reviewer-as-adversarial-review`: fewer than four reviewers loses a readiness dimension entirely.

Sources named: `framework/workflows/adversarial-review-pipeline-pack.md` (parent), `research/concepts/open-source-readiness.md` (the four dimensions), `generation/skills/license-and-attribution-auditor/SKILL.md` (dimension 2), `framework/constants/context-curation-discipline.md`, `framework/constants/human-approval-on-irreversible-actions.md`, REF-0201 (Fogel, *Producing Open Source Software*, 2nd ed. 2017), REF-0202 (GitHub `opensource.guide`).
