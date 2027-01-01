---
type: decision
description: "The standard (labels, forms, `intake` gate, reusable workflows, automations) lives in `andrade-filipe/.github` and Relativist is a thin caller."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L1-L38" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:48Z" }
---
- proven-by: [check](../fonte/conferencia.md)

W1 goal: every piece of Relativist work is an issue in a Project, the paved road is upstream, and merging needs no admin bypass. Relativist's backlog migrates into issues. Gate decisions D1–D4 come first because they change how tasks are wired, not whether they exist.

Execution requirement stated by the W1 plan: agentic workers use the sub-skill superpowers:subagent-driven-development or superpowers:executing-plans to implement it task by task, tracking steps with checkbox (`- [ ]`) syntax.

Stack: GitHub Issues (types, fields, sub-issues, dependencies), Projects v2, reusable Actions pinned by SHA, `gh` ≥ 2.108, github-script, cargo-deny, semgrep, cargo-nextest, CodeRabbit. Spec: `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` (§7.0, §7.1 U1–U9, §7.4 Q2–Q11, §7.5 C2–C4, §7.7 S1, §8 W1); account vs organization facts (accessed 2026-12-18) are under D1 in the W1 plan.

State at plan time (night of 2026-12-17/18):
- W0 PRs (log filter, connect timeout, advisories, Extended Tests) to merge first; W1 assumes them.
- Q2 (full `deny.toml`, replaces `cargo audit`) and C2 (SHA pins, zizmor): one PR, based on the advisories branch.
- U8 partly done (W0 PRs and the bincode / rustls-pemfile issues exist); the rest is Task 6.
- A `.github` draft existed locally, **not published**: `labels.yml`, issue forms, `intake.yml` + 7 tests, `rust-ci.yml`, `label-sync.yml`, `self-check.yml`.
