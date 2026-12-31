---
type: idea
description: "Audit open-source readiness in four isolated dimensions, triage them into one severity-ranked report, then remediate only with human approval (pack marked draft)."
serve_quando: ["I am about to make a repository public, or re-audit one, and need to know what could be missing."]
sources: [{ resource: "90037db:.claude/open-source-readiness/manifest.md#L17-L57" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:03Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:07Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Status: the pack's front matter (`dot-claude/open-source-readiness/manifest.md`) says `status: draft`, version 1.0.0.

Dimensions: Essential Docs; License & Attribution; Secrets & Git Hygiene; Security & CI/Governance. Remediation is optional.

It specializes `adversarial-review-pipeline-pack` (framework/workflows/adversarial-review-pipeline-pack.md) for the launch gate. Reviewers run in separate context windows so findings do not cross-contaminate.

- Substrate: runtime, parallel subagents per dimension, phase-serialized.
- Task class: mixed. Reviewer dispatch is research-breadth-coherent; aggregation and remediation (file by file, human gates) are decision-coherent.
- Aggregator: structured triage, severity categories, cross-reviewer corroboration counts, attribution per finding.
- Provenance: REF-0201 (Fogel), REF-0202 (GitHub opensource.guide), research/concepts/open-source-readiness.md.

Agents (manifest places them under `generation/packs/open-source-readiness/agents/`): `readiness-orchestrator`, `docs-readiness-reviewer` (dim 1), `license-readiness-reviewer` (dim 2), `secrets-git-reviewer` (dim 3: secret scan of working tree AND git history, .gitignore/.env, pre-commit), `security-ci-reviewer` (dim 4), `readiness-aggregator`, `readiness-remediator`.

Skills (generation/skills/):
- Dim 1: `addyosmani-documentation-adrs` (ADRs), `awesome-copilot-documentation-writer` (README/CONTRIBUTING).
- Dim 2: `license-and-attribution-auditor` (license choice, SPDX, DCO/CLA, relicense audit).
- Dim 3: `pocock-git-guardrails` (hygiene, branch protection, history safety), `pocock-setup-pre-commit` (hook, secret scan, .gitignore baseline).
- Dim 4: `auth-hardening-best-practices`, `stride-threat-modeling` (partial; informs SECURITY.md scope).
