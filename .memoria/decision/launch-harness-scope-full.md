---
type: decision
description: "Launch harness scope is full: repo-native RPI agents, a `CODING_STANDARDS` doc, SDD agents archived, readiness findings applied directly with plan approval as the human gate."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-25-open-source-launch-readiness-design.md#L50-L82,L178-L194" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Author's decision (2026-06-25):
- Author repo-native RPI agents and a `CODING_STANDARDS` doc.
- Retire the SDD agents to the archive.
- Apply the open-source-readiness findings directly. The author's plan approval is the human gate.

The design therefore put running the multi-agent readiness audit as separate gated subagents out of scope: it was to be folded into the direct remediation, since the author had pre-approved the plan.
