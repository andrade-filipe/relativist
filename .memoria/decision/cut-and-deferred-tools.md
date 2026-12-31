---
type: decision
description: "No tool that feeds nothing: Scorecard is cut, and semver-checks, profiling, kb-mcp and others wait for a named trigger."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L412-L455" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:31Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **Cut:** C8, the Scorecard badge.
- **Deferred, with trigger:**
  - Q8 semver-checks: after C7.
  - O5 profiling: when a perf regression needs a "why".
  - K5 `kb-mcp` and K8 coverage ratchet: after K7 level A shows value.
  - Other-harness adapters in E7: after the first verdict.
  - O3/O4/B1: after O2 measures the real RAM/CPU of the backend.
  - Rollout to other repos: W7.
