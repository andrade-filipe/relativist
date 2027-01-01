---
type: rule
description: "How eval tasks are built and graded stays only in the private repo, because an agent under evaluation can read the public one."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L168-L211" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Public planning states only what tasks E3, E4 and E5 deliver (design §7.2), each validated by script with no model:

- E3: 5 replay tasks; the validator passes 3 times on each with the same result.
- E4: 10 mutant tasks; same criterion.
- E5: 5 process tasks (authoring only; approval lane); a good scripted trajectory scores 1 and a bad one 0. No campaign uses them before the maintainer approves.

W2 has no showcase (outputs are CI summaries, a JSON graph and private eval files; the K3 site is the showcase, in W3) and no live tracking (Q4/Q5 write job summaries and the weekly issue; dashboards come with the first real campaign, W3/W4).
