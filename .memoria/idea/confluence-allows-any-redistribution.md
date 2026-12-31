---
type: idea
description: "Paper argument: strong confluence keeps results correct under any redistribution at any point, so hybrid coordinator, join, leave and hierarchical merge need only engineering, not new theory."
serve_quando: ["I want to let nodes reduce, join or leave mid-run, or merge hierarchically, and need to argue the result stays correct (or write that into the paper's discussion)."]
sources: [{ resource: "90037db:docs/roadmap.md#L317-L335" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Intended for the TCC Discussion (Section 5), covering roadmap features 2.1–2.4. Strong confluence guarantees correctness not only for a fixed distributed configuration but under any redistribution of work at any point during reduction:

- 2.1: the coordinator can take part in reduction without affecting the result.
- 2.2: workers can join mid-execution with fresh partitions without invalidating prior work.
- 2.3: workers can leave and their unreduced partitions be re-dispatched without rollback.
- 2.4: merge can be hierarchical because it is associative under confluence.

These properties are unique to Interaction Combinators among distributed reduction models: lambda calculus and term rewriting systems need explicit confluence checks or deterministic scheduling to achieve the same guarantees. v1 validates the fundamental property (distributed reduction = sequential reduction) with the simplest architecture. The evolutions are not speculative: they are direct corollaries of the same property, requiring only engineering effort, not new theoretical results. The prototype validates the foundation, the roadmap shows the breadth of what it enables, and the v2 instrumentation (D-011 + D-012) gives direct empirical signatures for the §2.40 break-even claim.
