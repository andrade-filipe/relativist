---
type: idea
description: "Write down roles, decision model and tiebreaker, keep at least 2 admins, and for organization code get legal, trademark, SBOM and dependency-license sign-off."
serve_quando: ["The project gains co-maintainers, depends on one admin account, or an institution asks about IP, trademark or licenses."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/security-ci-reviewer.md#L61-L121" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

GOVERNANCE.md (REF-0202 `governance-document-role-process-declaration`, REF-0201 Ch. 4):
- Roles, how each is earned, decision model (BDFL / meritocracy / liberal-contribution).
- Tiebreaker for disputes.
- At least 2 admin accounts, to prevent single-maintainer lock-in.

If applicable (REF-0202 `company-open-source-compliance-checklist`):
- Legal consulted on IP, trade secrets and patents for organization-originated code.
- Name checked for trademark conflicts.
- User data / SBOM review documented.
- Dependency license audit signed off before launch.

Apply `auth-hardening-best-practices` for access control and `stride-threat-modeling` to enumerate the threats SECURITY.md must cover.
