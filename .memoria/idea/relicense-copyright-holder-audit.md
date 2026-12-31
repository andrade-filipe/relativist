---
type: idea
description: "Before any license change, list every contributor from git history and get each holder's written consent, including employers for employee code."
serve_quando: ["I want to change the license of a project that others have contributed to."]
sources: [{ resource: "90037db:.claude/skills/license-and-attribution-auditor/SKILL.md#L175-L259,L260-L279" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:40Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Runs only when a license change is under consideration; otherwise mark NOT-TRIGGERED.

1. Enumerate contributors: `git log --format='%aN <%aE>' | sort -u`.
2. Identify employer-held contributions: employee code may carry employer copyright by default, whatever the project's origin.
3. Get and document written consent from each holder before changing anything.

Fails if a change is proposed without the audit or documented consent (`relicense-without-history-audit`). Relicensing is near-impossible without consent; Mozilla's multi-year Firefox and Thunderbird relicensing calibrates the effort (REF-0201 Ch. 9).
