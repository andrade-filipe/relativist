---
type: rule
description: "Partly out of date, open the note: Changes to the six rules, partition/merge protocol, SPEC-01 invariants or `reduce_all ≅ run_grid` need an issue before code, citing the spec."
sources: [{ resource: "90037db:GOVERNANCE.md#L1-L59" }, { resource: "90037db:docs/reference/next-steps.md#L59-L88" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:10Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** Model changes still need an issue first, but a small PR is merged by GitHub when `line / check`, `line / guard` and `line / review` pass, and the local gate is the single command `./check.sh` rather than three gates (GOVERNANCE.md, CONTRIBUTING.md).

- **Small changes** (bug fixes, docs, tests, non-architectural improvements): PR against `develop`. It is merged if correct, green on CI and following `CODING_STANDARDS.md`.
- **Architectural or model-affecting changes** (the six interaction rules, the partition/merge protocol, SPEC-01 invariants, the `reduce_all ≅ run_grid` contract): open an issue first. Cite the relevant spec. They are weighed against research integrity, not only code quality.
- **Disagreements:** discuss in the issue/PR; without consensus the maintainer decides and records the rationale.

To pick up a roadmap item: read its context and status tag in `docs/roadmap.md`, open an issue (especially if it touches the model; see `GOVERNANCE.md`), and keep the three gates green.

Following the RPI workflow (Research → Plan → Implement, `CONTRIBUTING.md`) was the rule for this until 2026-12. It was replaced as the mandatory way of working by the small `AGENTS.md` plus the note graph; RPI remains a technique you can choose to use.

Community expectations are in `CODE_OF_CONDUCT.md`. Contributions are accepted under Apache-2.0; contributing means agreeing to license the work under those terms.
