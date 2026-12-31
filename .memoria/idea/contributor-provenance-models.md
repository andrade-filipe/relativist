---
type: idea
description: "Declare a provenance model in CONTRIBUTING.md: DCO by default; a CLA only with a documented, concrete relicensing or foundation-stewardship reason."
serve_quando: ["Outside contributors are arriving and I must decide on sign-off, a CLA or nothing."]
sources: [{ resource: "90037db:.claude/skills/license-and-attribution-auditor/SKILL.md#L123-L174,L260-L279" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:40Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Model | Friction | When |
|---|---|---|
| Do-nothing (contributions implicitly under project license) | None | Small, low-risk, no relicensing foreseen; document the choice explicitly |
| DCO (`Signed-off-by:` per commit) | Minimal | Default; enough for most projects |
| CLA (signed legal instrument) | High | Only when relicensing rights or centralized copyright are concretely required; document why |

Passes when one model is declared in `CONTRIBUTING.md` or equivalent, with rationale if CLA. Remediation: add the `Signed-off-by` requirement; escalate a CLA to legal or the maintainer before adopting it.

`cla-by-default` suppresses casual contributors without justification.
