---
type: fact
description: "W0–W4 need no paid service; evals from W2 are paid per campaign with no monthly estimate before a pilot; the SDD migration costs a few million Sonnet tokens."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L475-L522" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Estimates from the design (§11):
- Planning night: 8 research subagents, 1 builder check and 1 critic, all Sonnet (~1.7 M tokens total), plus the planning session; local baseline ~15 min CPU plus the mutation sample.
- **W0–W4:** no paid service. Actions minutes are free on a public repo. Model tokens only for agent sessions that implement slices.
- **W2 onward:** eval runs are paid (or use the subscription) per campaign, with `approved_by` per paid cell. A first pilot is needed before any monthly estimate.
- **SDD retirement (M2–M8):** reading the specs is ~280 k tokens once; with writing, the separate verifier and the M5 eval, a few million Sonnet tokens in total. The pilot (M2) measures the real cost per cluster before the rollout is approved. The archive (~1.7 M tokens) is only searched for decisions, never read whole.
- **CodeRabbit:** free on public repos. PR-Agent (private repos) costs the tokens of the key it uses.
