---
type: guide
description: "Package P2 turns the draft into an AGENTS.md of at most 100 lines, imported by CLAUDE.md, adds S3, and drops only rules whose check has merged."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L391-L413" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
status: deprecated
superseded_by: "../fact/agents-md-is-the-one-page.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `AGENTS.md` already exists and is imported by `CLAUDE.md`, as part of a new small harness that takes the place of #93 and has its own stop rules and three merge checks instead of this package's draft (docs/current-phase.md, AGENTS.md).

- Start from the draft: 40–100 lines, an index, for any harness. Hold back its lines about `docs/kb/` and `docs/adr/` (they are P3).
- Import it from `CLAUDE.md` with `@AGENTS.md`.
- S2 (stop on an unconfirmed assumption that changes a contract) is in the draft. Add S3, which is not: Effort > 3 → the first PR proves the riskiest assumption. Add its review line to `.coderabbit.yaml` too (#78, #62).
- The stop rule must also work with no issue to write in and nobody to answer; keep the draft's part on that, or an unattended run can only stall. It loosens one maintainer rule (his OK before code on the core, the wire format or security) for a branch only; the merge still needs the OK. The PR says so in its first lines.
- Drop only rules whose check has merged (Task 13), and link the rules table.
- H4: complete the draft's table of model limits.
- Fix the contradictions the rules table lists in `CLAUDE.md`, `CODING_STANDARDS.md` and `CONTRIBUTING.md` (its order 7). They wait for this package because agents are sent to those files.

Merge into `develop` needing the maintainer's OK was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass (`main` and what cannot be undone still wait for the owner).

Ready when `wc -l < AGENTS.md` is ≤ 100, `grep -cx '@AGENTS.md' CLAUDE.md` prints `1`, and each dropped rule has a merged check.
