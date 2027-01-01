---
type: fact
description: "The design lists 12 things only the maintainer can do or decide, from account scopes and branch rules to paid cells, crates.io, agent identity and bincode 2."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L475-L522" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

As listed in the design (§12); some may since be done.
1. U0: update `gh`, grant the `project` scope, check Settings → Planning and the GitHub plan.
2. Create the public `andrade-filipe/.github` repo (a local draft is ready).
3. Install the CodeRabbit app on Relativist (Q9).
4. Change the branch rules (Q10): removes the admin bypass habit.
5. Approve paid eval cells (from the W2 baseline run on) and the user-level telemetry config (B1).
6. Decide crates.io publication (C7): irreversible.
7. Where private eval tasks live: decided 2026-12-18, the private `evals` repo.
8. Decide the agent identity: GitHub App or machine account (§7.0).
9. Decide on bincode 2 (unmaintained, and it is the wire format): accept with an expiry, or plan a migration.
10. Keep Docker Desktop running when evals run (Harbor's sandbox).
11. Review the SDD-migration pilot (M3): node shapes and a sample of dropped requirements.
12. Approve the design; then each wave becomes a plan (`writing-plans`) and issues.
