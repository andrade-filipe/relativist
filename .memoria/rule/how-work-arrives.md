---
type: rule
description: "Draft rule: start only on agent-ready issues (a direct task counts as the issue), never human-only ones; core, wire or security need an OK on the plan first."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L40-L105" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
status: deprecated
superseded_by: "../rule/work-alone-until-merged.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The active AGENTS.md replaced that draft: an agent works alone until the change is merged and needs no plan OK for core or wire changes that a later commit can undo, listing them under "Decided for you" (AGENTS.md).

From the AGENTS.md draft, **not active**.
- Work is a GitHub issue. Start only when labelled `agent-ready`: acceptance is a command with expected output, scope and out of scope are written, no assumption is open.
- `human-only` issues are not for agents.
- A task given directly is the issue: start, and follow the same rules.
- A change to the core, wire format or security needs the maintainer's OK on the plan before any code.
- Proposed exception (loosens today's rule, pending the maintainer's acceptance): if given such a task directly and nobody can answer, write the plan in the final report, make only the change the task asks for, on your branch, and say the plan had no OK. Merging still needs it.
