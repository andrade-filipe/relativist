---
type: idea
description: "The addyosmani-documentation-adrs skill says to document the why (ADRs, gotcha comments), with agents allowed to propose ADRs but humans reviewing and accepting them."
serve_quando: ["Past decisions keep being reargued, or agents keep falling into the same known traps in the code."]
sources: [{ resource: "90037db:.claude/skills/addyosmani-documentation-adrs/SKILL.md#L1-L16,L105-L190" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:13Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Adapted from Addy Osmani's documentation and ADR patterns (MIT, https://addyosmani.com/blog/adr/). Triggers: "record decision", "write ADR", "document why", `/adr`.

- Comment the why, not the what. Put known gotchas in the doc comment (such as a required call order and what breaks otherwise), pointing to the ADR with the rationale.
- Public APIs: document parameters, returns, errors and an example next to the types.
- README covers: Quick Start, commands table, architecture overview linking to ADRs, contributing guidelines.
- For agents: rules files (conventions), up-to-date specs (build the right thing), ADRs (avoid re-deciding), inline gotchas (avoid traps).
- Limits: ADR upkeep is manual, and humans must accept what agents propose; docs drift unless part of the PR process; full ADR discipline is excessive for prototypes.
