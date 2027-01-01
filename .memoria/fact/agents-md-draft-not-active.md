---
type: fact
description: "The 2026-12-24 AGENTS.md draft is not in force (CLAUDE.md is); it was planned to activate after the W2 baseline, with listed preconditions, in one PR through the eval gate, a gate retired in 2026-12."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L10-L39" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
status: deprecated
superseded_by: "../fact/agents-md-is-the-one-page.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** AGENTS.md is in force as the one page for every agent and CLAUDE.md imports it, replacing the draft and its activation plan (AGENTS.md, CLAUDE.md, docs/current-phase.md).

AGENTS.md draft: status and activation.

**It is a draft; no agent should follow it.** The plan of 2026-12-24 was: no harness change goes in before the W2 baseline has a number (design §8, W3). Then the text between its two dividers (`BEGIN DRAFT OF /AGENTS.md` and `END DRAFT OF /AGENTS.md`) becomes `/AGENTS.md`, `CLAUDE.md` imports it with `@AGENTS.md`, and both go through the eval gate in one PR. Source: `docs/superpowers/specs/2026-12-24-agents-md-draft.md`.

That a harness change must pass the evals gate was the rule until 2026-12; now it merges like any other change into `develop`, once the required checks and an automatic review pass.

Before activating:
- "Rules a check enforces" describes the state after steps 1–6 of `2026-12-24-claude-md-rules-to-checks.md`. Remove any line whose check has not landed.
- Settle that page's open decisions: newtype IDs, derives, the clock in the core.
- Update the `docs/specs/` lines if slice M8 already removed the folder.
- "A person merges" follows design §7.0; decision 11 of the W3 plan (`docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md`, linked from the specs as `../plans/2026-12-24-w3-first-harness-changes.md`) may change it. That only the maintainer merges into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.
- The line "If you were given such a task directly and nobody can answer" **loosens a maintainer rule**: today no code on the core, wire format or security starts without the maintainer's OK. It applies only to a branch in a run without a person; in the draft, merge still needs the OK. The P2 PR must say this in plain words, and the maintainer accepts or rejects it there.
- Draft links are written for the repository root, so they do not open from the draft page.
- Slice K6 also asks that the first ADR record this standard. ADR 0001 is about the knowledge-base graph, so that ADR is still to be written.
