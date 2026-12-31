---
type: idea
description: "Pick by intent: MIT/BSD for adoption, Apache-2.0 for a patent grant, GPL/LGPL to keep derivatives free, AGPL to cover network use; always verbatim."
serve_quando: ["I am choosing or changing a license and do not know which fits what I want others to be able to do."]
sources: [{ resource: "90037db:.claude/skills/license-and-attribution-auditor/SKILL.md#L66-L122,L260-L279" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Intent | License | Property |
|---|---|---|
| Maximum adoption, proprietary derivatives allowed, no patent concern | MIT, BSD-2-Clause or BSD-3-Clause | Short, minimal permissive |
| Maximum adoption with explicit patent grant | Apache-2.0 | Patent grant and NOTICE obligation |
| Derivatives stay free, distributed as binaries | GPL-2.0-or-later | Strong copyleft on distribution |
| Derivatives stay free, proprietary code may link | LGPL-2.1-or-later | Weak copyleft, library-safe |
| Close the SaaS/network loophole | AGPL-3.0 | Copyleft on network use |

Verify that the license is OSI-approved or DFSG-compliant, GPL-compatible with all runtime dependencies, and verbatim standard text.

- Pass: recognized OSI SPDX identifier, matching one intent row, verbatim.
- Fail: bespoke text, unrecognized identifier, or intent not matching the license class. Fix, with human approval: use the verbatim standard text and settle intent interactively with the owner.
- Genuinely ambiguous: emit `UNCERTAIN — consult legal counsel`, not a forced verdict.

Bespoke terms (`bespoke-license`) cause incompatibility, legal ambiguity and contributor distrust.
