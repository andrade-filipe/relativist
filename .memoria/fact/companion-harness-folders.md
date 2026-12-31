---
type: fact
description: "Beside the RPI agents, .claude/ holds reusable skills, the open-source-readiness audit pack used for launch, and rpi-pipeline, the upstream pack the agents were adapted from."
sources: [{ resource: "90037db:.claude/agents/README.md#L61-L81" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
status: deprecated
superseded_by: "../fact/agents-md-is-the-one-page.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The skills, the audit pack, `rpi-pipeline` and the RPI agents are gone, and `.claude/` holds only `settings.json` (.claude/settings.json).

- `.claude/skills/`: reusable in any phase (doc-curator, license auditing, git guardrails, pre-commit, documentation, threat modeling).
- `.claude/open-source-readiness/`: audit pack used to bring the repo to open-source launch quality.
- `.claude/rpi-pipeline/`: upstream RPI pack the repo-native agents are adapted from.

Planned removals: [w3-p1-slim-harness](../guide/w3-p1-slim-harness.md).
