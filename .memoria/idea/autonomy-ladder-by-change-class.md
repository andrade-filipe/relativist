---
type: idea
description: "Widen agent autonomy per change class only on measured evidence; in the 2026-12-17 design, core engine, wire format and security keep approval until evals match the maintainer."
serve_quando: ["I want agents to merge some changes without me and must decide which kinds, and on what evidence."]
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L475-L522" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:26Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

From the professional-standard design (§9). When it was written (2026-12-17), every class was in the human lane.

| Class | Next lane | Evidence required |
|---|---|---|
| Dependency bumps (patch/minor) | agent implements, auto-merge after green gates | 10 consecutive bot PRs green, none reverted |
| Docs and KB-only changes | agent + maintainer merge; later auto-merge | `kb check`, link validator and CodeRabbit clean for 20 PRs (for auto-merge) |
| Tests-only additions | agent + maintainer merge | mutation score must not drop |
| Bug fixes in shell modules (`io`, `config`, CLI) | agent with `agent-ready`, maintainer merge | none further stated |
| Core engine (`net/ reduction/ partition/ merge/`), wire format, security | `approval` lane permanently until the evals pass | default harness passes the process tasks (E5) and the core replay tasks at ≥ the maintainer's own rate |

That only the maintainer merges into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.

A rule starts as a warning and becomes blocking only by explicit promotion (P9). For new checks, see the later answer in decision/new-checks-block-at-once.
