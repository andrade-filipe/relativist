---
type: rule
description: "With no issue or nobody to answer, report the open assumption and do only independent work; also stop when a rule and the task ask for different things."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L40-L105" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
status: deprecated
superseded_by: "../rule/work-alone-until-merged.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** An agent no longer stops and waits on an assumption a later commit can undo, even one about a contract: it follows its recommendation and lists it under "Decided for you" (AGENTS.md, "When to stop and ask").

Stopping: what else the draft says.

From the AGENTS.md draft (not active), extending rule/stop-on-unconfirmed-assumption:
- A contract includes API, schema, wire format, file format, and where something appears in a UI. Do not pick the likely answer and go on.
- In the issue write what you assumed, what depends on it and who can confirm it; then wait, continuing only with work that does not depend on the answer. The draft also says to label the issue `needs-clarification`.
- That label was the rule until 2026-12 and was retired; what stands in its place is the assumption written in the issue, with the stop itself unchanged. On `develop` at 2026-12-26, `.github/workflows/intake.yml` still describes setting the label.
- If there is no issue, or nobody can answer, write the open assumption in the final report and do only the part that does not depend on it.
- Stop the same way when a rule in the file and the task ask for different things.
