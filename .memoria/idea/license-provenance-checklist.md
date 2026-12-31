---
type: idea
description: "Partly out of date, open the note: Check license intent, OSI and dependency compatibility, verbatim LICENSE, SPDX/NOTICE, DCO preferred over CLA, and every copyright holder's consent for a proposed or recent license change."
serve_quando: ["I want to change the license (or just did), accept outside contributions, or check that others can legally use the code."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/license-readiness-reviewer.md#L29-L88,L89-L111" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The checklist still applies, but the `license-and-attribution-auditor` skill it says to run it through is no longer in the tree, where `.claude/` holds only `.claude/settings.json`.

Via the `license-and-attribution-auditor` Skill. Goal: find gaps that leave consumers unable to use the code, contributors unable to understand what they sign, or relicensing impossible.

Selection:
- Explicit permissive-vs-copyleft decision matching intent (REF-0201 `license-selection-by-reciprocity-intent`).
- OSI-approved / DFSG-compliant (REF-0202 `license-selection-by-intent`).
- All dependency licenses compatible with the declared one (both sources).

Application:
- Top-level LICENSE or COPYING with full verbatim text (REF-0201 `apply-license-canonically`).
- Public repo without it is a hard blocker (REF-0202 `public-repo-licensed-corrective`).
- Never bespoke or modified terms (REF-0201 `never-write-your-own-license`).
- `SPDX-License-Identifier` per source file; report coverage % (REF-0201 `apply-license-canonically`).
- Apache 2.0: NOTICE file present.

Provenance:
- DCO or CLA declared in CONTRIBUTING (REF-0201 `contributor-provenance-tracking`).
- Prefer DCO for low friction (two-source consensus); CLA only with a documented, concrete relicensing reason.
- Grep the repo for `Signed-off-by` lines, along with SPDX identifiers and license headers.

Relicensing: if a license change is proposed or recent, every copyright holder in git history must have been identified and have explicitly consented (REF-0202 `copyright-holder-audit-for-relicensing`).
