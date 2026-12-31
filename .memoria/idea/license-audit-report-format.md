---
type: idea
description: "Report all seven criteria with fixed severities, detail only non-passing ones, and prefer UNCERTAIN to a false PASS."
serve_quando: ["I am writing up a license audit and need a structure that does not overstate legal certainty."]
sources: [{ resource: "90037db:.claude/skills/license-and-attribution-auditor/SKILL.md#L175-L259,L260-L279" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:40Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Title `License and Attribution Audit Report`, with repository name or path, ISO 8601 audit date and declared SPDX identifier or "none".

Summary table (`#`, Criterion, Verdict, Severity):

| # | Criterion | Verdicts | Severity |
|---|---|---|---|
| 1 | Public does not equal licensed | PASS/FAIL | BLOCKER |
| 2 | License selection defensibility | PASS/FAIL/UNCERTAIN | HIGH |
| 3 | Canonical application (SPDX + NOTICE) | PASS/FAIL | HIGH |
| 4 | Contributor provenance | PASS/FAIL | MEDIUM |
| 5 | Dependency compatibility | PASS/FAIL/UNCERTAIN | HIGH |
| 6 | Public-but-unlicensed period | PASS/FLAG | LOW |
| 7 | Pre-relicense history audit | PASS/NOT-TRIGGERED/FAIL | HIGH if triggered |

Findings cover only FAIL, UNCERTAIN or FLAG: criterion number and name, verdict, evidence (file presence, header coverage %, dependency and license) and `Remediation: HUMAN APPROVAL REQUIRED — <action>`. End with next actions, highest severity first.

Anything that writes `LICENSE`, SPDX headers, `NOTICE` or `CONTRIBUTING.md` needs explicit operator confirmation. `emit-pass-when-uncertain` is an anti-pattern: false confidence on a legal question is worse than an explicit UNCERTAIN.
