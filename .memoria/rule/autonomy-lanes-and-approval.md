---
type: rule
description: "Every slice has an ID, a runnable done criterion and a lane (agent, approval, human); approval is re-applying agent-ready; maintainer-only merge into develop was retired in 2026-12."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L173-L201" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
status: deprecated
superseded_by: "../rule/work-alone-until-merged.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** There are no lanes or plan approval by re-applying agent-ready: an agent works alone until the change is merged, decides what a later commit can undo, and labels needs-owner only for what cannot be undone or after the same failure three times (AGENTS.md, "When to stop and ask").

- Each slice has an **ID**, a **done criterion you can run**, and a lane: `agent` (may implement and open the PR), `approval` (agent plans, maintainer approves before implementation), `human` (maintainer only).
- Merge is always the maintainer's (design §7.0). Who merges into `develop` was still open as decision 11 of the W3 plan (`docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md`), with the design's rule as the default.
- Maintainer-only merge into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.
- Approval lane: the agent posts its plan on the issue and labels `agent-blocked`; the maintainer approves by re-applying `agent-ready`, the auditable OK.
- Approvals are batched into one review point per wave, so agent-lane slices go first in each wave.
- Size is given only where it was counted.
