---
type: idea
description: "REF-004, 007–012 and 017 cover session-typed protocols, grid challenges, distributed graph rewriting, master-worker fault tolerance and semantic commutativity."
serve_quando: ["I need prior work to model the distributed protocol, handle concurrency and fault tolerance in a grid, or justify distributing graph rewriting."]
sources: [{ resource: "90037db:docs/theory-bridge.md#L184-L236" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Distributed / grid**
- REF-004, Andersen & Sergey 2021, DPC (Protocol Combinators): session-typed distributed protocol modeling. Cited by TCC §2.3.
- REF-007, Casanova 2002, Distributed Computing Issues in Grid Computing: grid challenges. Cited by TCC §2.4.
- REF-008, Montanari & Rossi c.1997, Distributed Systems with Sync (graph rewriting): binary port synchronization. Cited by DISC-008 v2, TCC §5.
- REF-009, Degano & Montanari 1987, A Model for Distributed Systems (graph): partial causal ordering. Cited by TCC §5.
- REF-011, Wang et al. 2008, DDGrid: concurrency and fault tolerance, master-worker + SEDA. Cited by DISC-007 v2, ROADMAP.
- REF-017, Foster, Kesselman & Tuecke 2001, The Anatomy of the Grid: virtual organizations, layered architecture. Cited by TCC §2.4.

**Marginal / supplementary**
- REF-010, Blostein et al. 1995, Graph Rewriting Issues. Cited by TCC §5.
- REF-012, Saraph & Herlihy 2019, Smart Contracts (speculative concurrency): semantic commutativity. Cited by DISC-010.
