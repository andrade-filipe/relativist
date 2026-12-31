---
type: fact
description: "CLAUDE.md and agent files do not point directly at docs/kb/, so KB nodes can be added before the commit-pinned baseline."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L226-L263" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
status: deprecated
superseded_by: "../fact/agents-md-is-the-one-page.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `AGENTS.md`, which `CLAUDE.md` imports, now points every agent directly at `docs/kb/`, and the `researcher` agent is gone (AGENTS.md).

As written in the W3 plan: `CLAUDE.md` and the agent files do not point directly at `docs/kb/`, and the baseline is pinned to a commit. One indirect path exists: `researcher` is sent to the specs, and `docs/specs/README.md` mentions `docs/kb/`. So agents in daily work can reach new nodes, but a campaign run sees only its recorded variant and the docs its task already had. The specs stay until task 24, so nothing is lost meanwhile.
