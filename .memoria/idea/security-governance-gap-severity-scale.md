---
type: idea
description: "CRITICAL: neither SECURITY.md nor a private reporting channel, no default-branch protection, or organization code going public without legal sign-off; HIGH includes no dependency monitoring or no CI."
serve_quando: ["A security or governance audit returned gaps and I must order them before going public."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/security-ci-reviewer.md#L31-L60,L61-L121" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- CRITICAL: no SECURITY.md and no private channel (vulnerabilities go public by default); no default-branch protection; organization code going public without legal sign-off.
- HIGH: SECURITY.md exists but describes no private channel; no dependency monitoring; no CI at all; no governance document in a multi-contributor project.
- MEDIUM: issue templates missing; labels absent or lacking `good first issue`; single admin; CI without status checks on PRs.
- LOW: PR template missing; no tiebreaker in GOVERNANCE; Dependabot alerts unrouted.
- INFO: all present; note positive practices.

The source is inconsistent: the reviewer's opening bias calls missing written governance CRITICAL, while this scale says HIGH (multi-contributor).
