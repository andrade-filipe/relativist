---
type: rule
description: "Partly out of date, open the note: Harness changes and agent autonomy are to be justified by measured results from harness- and model-agnostic evals; the mandatory evals gate for harness changes was the rule only until 2026-12."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L10-L63" }, { resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-grelha.md#L8-L38" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
**Since the switch to `AGENTS.md`:** Agent-written changes can now merge on `line / check`, `line / guard` and `line / review` with zero approvals and no eval evidence, contrary to the Design §9 condition the note states, but changes to the harness files in `.github/CODEOWNERS` (`AGENTS.md`, `.claude/`, `check.sh`, `.github/`) still need the maintainer's approval (docs/MAINTAINER-GITHUB-SETUP.md §4.3, .github/CODEOWNERS).

That a harness change must pass the evals gate was the rule until 2026-12; that requirement is retired.

Maintainer premise (2026-12-17): benchmarks and evals are mandatory; every change to the harness, and later every increase in agent autonomy, is justified by a measured result, not a feeling.

- The eval suite says *better / worse / inconclusive* for any harness change (R2); the product also gets continuous performance benchmarks.
- More than one agent harness is in use and more may come: the task set is neutral, each harness/model plugs in through an adapter, and who pays is decided per run ("it depends on the case"; a fixed subscription via headless CLI was not adopted).
- Design §9: no change class goes agent-merged without eval evidence.
