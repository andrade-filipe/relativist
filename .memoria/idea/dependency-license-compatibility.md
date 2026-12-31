---
type: idea
description: "Every runtime dependency must be compatible with the outbound license; GPL/AGPL copyleft against permissive bundled code and non-OSI clauses are the traps, and doubtful cases go to legal counsel."
serve_quando: ["I want to add a GPL or AGPL dependency, or a dependency has an odd license."]
sources: [{ resource: "90037db:.claude/skills/license-and-attribution-auditor/SKILL.md#L1-L26,L123-L174,L260-L279" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Check each runtime dependency against the GPL compatibility matrix and OSI norms, before bundling. Look especially for GPL/AGPL copyleft against permissive bundled code.

- A permissive project (MIT or Apache-2.0) bundling a strong copyleft dependency (GPL) may be restricted from distributing the combined work under permissive terms.
- An AGPL project depending on GPL-2.0-only code may hit version-incompatibility linking restrictions.
- A non-OSI clause (non-commercial, no-AI-training, Commons Clause) makes compatibility uncertain.

Pass: all are OSI-approved and compatible. Fail: a confirmed incompatible dependency is in the distribution. For dual-licensed, unusual, non-OSI or edge cases, emit `UNCERTAIN — consult legal counsel before bundling` for that dependency.

Remediation (human approval for dependency changes): replace it with a permissive alternative, or break copyleft propagation with an optional plugin, subprocess boundary or dynamic loading.

Anti-pattern: `ignore-dependency-licenses`.
