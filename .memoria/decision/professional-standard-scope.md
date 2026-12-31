---
type: decision
description: "The Relativist pilot (2026-12-17 design) changes no engine behaviour beyond baseline fixes and observability, leaves the frozen article material alone and self-hosts no heavy platforms."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L10-L63" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:26Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Scope of the professional AI-era standard. Meant for every project the maintainer fully owns; Relativist is the pilot.

**Goals** (these G1–G6 are plan goals, not the correctness claim G1): one upstream on GitHub Projects, agent-operable with cross-repo views and filters; harness-agnostic evals plus performance benchmarks; observability of coordinator ↔ workers and of agents' work; mandatory PR gates (CodeRabbit for AI review); CI/CD and release with provenance, so autonomy has a process to run inside; a graph-structured Knowledge Base optimized for LLMs, rendered for humans with Starlight.

**Non-goals**
- Product code changes only to fix what the baseline found (vulnerable dependencies, the log filter bug, the slow test) and to wire observability.
- No rewrite of `reproduce_article/` or the frozen `v1-feature-complete` branch.
- No Plane, Langfuse or SigNoz in production mode on a ~4-core laptop.

The research notes behind tool choices are kept privately by the maintainer; the local baseline (design §3) is dated 2026-12-17. That it runs locally with open tools only is answer R5 in the decision log, `docs/superpowers/specs/2026-12-17-padrao-profissional-grelha.md`.
