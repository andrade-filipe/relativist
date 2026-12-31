---
type: idea
description: "Docs gaps block hardest when a file is missing or a stranger cannot legally use or contribute (CRITICAL); absent key sections are HIGH."
serve_quando: ["My docs audit found many gaps and I need to decide which block going public."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/docs-readiness-reviewer.md#L83-L104" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- CRITICAL: file missing entirely (no README, no CONTRIBUTING), or a stranger is legally unable to use or contribute (no license signal in README).
- HIGH: file exists but a load-bearing section is absent (no enforcement plan in CoC, no install step in README).
- MEDIUM: section incomplete or misleading (install assumes an unreachable environment).
- LOW: style or polish; a motivated contributor could work around it.
- INFO: observation, no action.
