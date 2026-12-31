---
type: decision
description: "Partly out of date, open the note: CodeRabbit reviews every PR but only comments and never writes code; required checks are in ci.yml and branch-policy.yml, and since 2026-12 GitHub merges into develop once they and an automatic review pass (main still waits for the owner)."
sources: [{ resource: "90037db:.coderabbit.yaml#L1-L114" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:10Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The required checks are the three `line` checks of `pr.yml` rather than `ci.yml` and `branch-policy.yml` (which only informs), the `.coderabbit.yaml` header already says GitHub merges, and the default branch is `develop`, not `main` (.coderabbit.yaml, docs/MAINTAINER-GITHUB-SETUP.md §4).

Design slice Q9, configured in `.coderabbit.yaml` (schema: `https://coderabbit.ai/integrations/schema.v2.json`). It has **no effect until the CodeRabbit GitHub App is installed** on the repository (issue #62).

- **Authority:** `request_changes_workflow: false`. Required checks live in `ci.yml` and `branch-policy.yml`.
- **Merge:** that only the maintainer merges into `develop` was the rule until 2026-12, and the header comment of `.coderabbit.yaml` still says it. Now GitHub merges once the required checks and an automatic review pass; `main` and what cannot be undone still wait for the owner.
- **Never writes code:** `finishing_touches` docstrings, unit_tests, simplify, autofix, fix_ci and resolve_merge_conflict are all off.
- **No duplicate tools:** clippy and semgrep already run in CI with the project's rules (opengrep is a fork of semgrep), so clippy, semgrep and opengrep are off. languagetool and markdownlint are off because prose and Markdown style are not reviewed.
- **Tone:** "Be brief. Report only what can go wrong: name the input or state and the wrong result. No praise, no style." `en-US`, profile `chill`, `early_access: false`, chat art off.
- **Scope:** auto review on, drafts off, base branch `develop` (the default branch `main` is always included), ignores `dependabot[bot]`. Path filters exclude `Cargo.lock` and `docs/_archive/**`.
- **Noise off:** suggested labels (labels follow the intake gate and `labels.yml`, not a guess), suggested reviewers, fortune, sequence diagrams.
- **Summary** goes in the bot's walkthrough comment (`high_level_summary`, `high_level_summary_in_walkthrough`): the PR description belongs to its author.
- **Public-repo guard:** anyone can talk to the bot, so learnings wait `approval_delay: 30` days for the maintainer to reject them.
- **Issues** go through the intake gate (`needs-triage`): `issue_enrichment` planning and auto_planning are off. The gate's other label, `needs-clarification`, was the rule until 2026-12 and is retired; `needs-triage` stays.
