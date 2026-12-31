---
type: fact
description: "W3 takes a harness baseline, then changes what agents read in three measured packages, while specs move to the KB and the site goes live."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L1-L18" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

A **harness change** is any change to what an agent reads: `CLAUDE.md`, `AGENTS.md`, `.claude/`, agent hooks, ignore rules, and docs an agent is told to read. Requiring each one to pass the evals gate was the rule until 2026-12; the gate is no longer required.

Two repos: private `andrade-filipe/evals` gets the missing eval pieces and runs campaigns; public Relativist gets everything else as small PRs into `develop`. Stack: Rust 1.96, `cargo xtask kb`, semgrep 1.189.0 (as in CI), Harbor (pinned in the private repo), Astro Starlight with `starlight-llms-txt` and `starlight-links-validator` (new, only under `site/`).

The plan requires agentic workers to implement it task by task with the sub-skill `superpowers:subagent-driven-development` or `superpowers:executing-plans`, using checkbox (`- [ ]`) steps.

- Plan: `docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md`.
- Design: `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` §7.0, §7.2, §7.6, §7.6.1, §7.7, §7.8, §8 row W3.
- Status: `docs/current-phase.md`. Issues: #57, #63–#67.
- Siblings: `docs/superpowers/specs/2026-12-24-agents-md-draft.md` (K6, a draft) and `docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md` (H2).
