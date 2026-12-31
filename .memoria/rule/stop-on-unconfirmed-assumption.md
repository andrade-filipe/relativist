---
type: rule
description: "A new unconfirmed assumption that changes a contract (UI location, API, schema, wire format) means stop and write it down; the needs-clarification label was retired in 2026-12."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L386-L411" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
status: deprecated
superseded_by: "../rule/work-alone-until-merged.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** A contract assumption that can be undone no longer stops work and is listed under "Decided for you"; only what cannot be undone, or three identical failures, gets needs-owner (AGENTS.md).

Stop, write the assumption down, label `needs-clarification`. This anti-assumption pillar answers the error that triggered the standard and costs almost nothing. Designed for `AGENTS.md`, approval lane.

The `needs-clarification` label was part of the rule until 2026-12, when the label was retired.

Check: the process eval tasks (E5) pass for the default harness (tasks designed, to be written and approved as of the design).
