---
type: idea
description: "A past public period without a license is only a low-severity flag: record when the license was added and consider stating whether earlier use is condoned."
serve_quando: ["Was this code ever public without a license, and does that matter?"]
sources: [{ resource: "90037db:.claude/skills/license-and-attribution-auditor/SKILL.md#L175-L259" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:40Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Passes if a license exists now and the repository was never public without one, or a relicensing notice covers that period retroactively.

Otherwise flag LOW: people who forked or used the code in that window got no explicit rights. Document the date the license was added, in a commit or the project history. Consider a statement in CHANGELOG or the repository description on whether the copyright holder condones that historical use. The critical blocker remains having a license going forward.
