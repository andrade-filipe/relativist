---
type: idea
description: "Draft each open-source readiness fix, apply it only after explicit approval, halt if approval is unavailable, and record every outcome."
serve_quando: ["\"My repo is missing security and governance basics and I want an agent to add them without doing anything behind my back.\""]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/readiness-remediator.md#L73-L137" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Each gap: draft, request approval, write on yes.

- **Missing `.gitignore`:** baseline from the `pocock-setup-pre-commit` Skill (build output, .env, OS files, IDE files).
- **No secret-scan hook:** `.pre-commit-config.yaml` with `detect-secrets` or `gitleaks`; tell the operator to run `pre-commit install`.
- **No SECURITY.md:** supported versions, private reporting channel placeholder (email alias or GitHub Security Advisories), response time, disclosure process.
- **No issue/PR templates:** `.github/ISSUE_TEMPLATE/bug_report.md`, `.github/ISSUE_TEMPLATE/feature_request.md`, `.github/PULL_REQUEST_TEMPLATE.md`, using the `auth-hardening-best-practices` Skill's template patterns; approve each one.
- **No GOVERNANCE.md:** first ask "Which governance model? (BDFL / meritocracy / liberal-contribution)?", then draft roles, earning criteria, decision model, tiebreaker.
- **No CI:** detect language/toolchain from the tree; draft `.github/workflows/ci.yml` or equivalent running build and tests on PRs.

**Gate:** if the approval tool is unavailable or the operator does not respond, write `{status: halted, reason: approval-unavailable}` to the summary and stop. Never proceed past an unanswered request, or chain approvals for irreversible actions without operator intervention for each.

**Record** each action, executed or declined, in `review-state/round-<N>/remediation-summary.yaml`:

```yaml
remediation_summary:
  round: <N>
  timestamp: <ISO 8601>
  items:
    - id: "dim2-001"
      action: "create LICENSE (Apache 2.0)"
      status: completed | declined | halted
      approval_record: "operator confirmed at <timestamp>"
      file_written: LICENSE
```
