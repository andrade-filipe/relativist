---
type: idea
description: "Before going public: private vulnerability channel, dependency alerts, issue/PR templates and labels, protected default branch with graded access, and minimal CI."
serve_quando: ["I am about to make a repository public, or want to check nothing is missing for outside contributors and vulnerability reports."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/security-ci-reviewer.md#L31-L60" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Goal: avoid a reactive crisis at the first vulnerability report or dispute.

- Root `SECURITY.md` with a private channel separate from the public tracker (email alias, GitHub Security Advisories, form); check whether it covers both vulnerabilities and Code of Conduct reports or they are separate (REF-0202 `private-reporting-channel-for-security-and-coc`).
- Dependabot, Renovate, Snyk or FOSSA active before the project scales, with alerts routed to a maintainer (REF-0202 `maintenance-automation-tool-stack`).
- Issue templates (`.github/ISSUE_TEMPLATE/`) requiring reproduction steps and environment, routing or closing submissions that skip required fields; PR template (`.github/PULL_REQUEST_TEMPLATE.md` or `.github/PULL_REQUEST_TEMPLATE/`) (REF-0202 `issue-pr-template-automation`).
- Labels for type, skill level and status, including `good first issue`, the highest-leverage newcomer label (REF-0202 `labeled-issue-taxonomy`).
- Default branch requires PR reviews and status checks, forbids force-push; merge rights separate from contribution rights, granted incrementally (partial then full) on demonstrated trust and current contribution (REF-0202 `commit-access-protected-branch-strategy`, REF-0201 `committer-access-gradation`).
- At least one CI workflow keeping build and tests unbroken on PRs; automate intake drudgery (labels, stale issues, format checks) (REF-0201 `automation-ratio-rule`).
