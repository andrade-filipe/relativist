---
type: idea
description: "Apply a license canonically: verbatim text, SPDX headers on at least 95% of own source files, and, when the project is Apache-2.0, a NOTICE if bundled third-party code requires attribution."
serve_quando: ["I have picked a license and wonder whether source files need headers and whether I need a NOTICE."]
sources: [{ resource: "90037db:.claude/skills/license-and-attribution-auditor/SKILL.md#L66-L122" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- `LICENSE`/`COPYING` holds the full text, verbatim, not paraphrased.
- Each source file that is neither vendored nor auto-generated carries copyright holder, year(s) and `SPDX-License-Identifier: <id>`.
- Project licensed Apache-2.0: `NOTICE` for required third-party attributions.
- GPL-2.0-or-later: file headers include "or any later version".

Pass (machine-auditable): license file present and verbatim, SPDX header coverage at or above 95% (excluding vendored and auto-generated code), and `NOTICE` present when the project's license is Apache-2.0 and bundled third-party code requires attribution.

Fails when headers are missing on more than 5% of files, the Apache `NOTICE` is absent, or the text is paraphrased. Remediation needs human approval: add `Copyright <year> <holder>` and the SPDX line, and generate `NOTICE` from third-party attribution requirements.
