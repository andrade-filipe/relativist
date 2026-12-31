---
type: decision
description: "On 2026-12-17 the maintainer retired the SDD format because the specs cost too much context; the whole corpus becomes a typed, LLM-first Knowledge Base graph (Starlight for humans) and leaves the live tree, with no graph database."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L311-L343" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Decided by the maintainer, 2026-12-17. In hindsight the specs grow context too much: they are verbose, hard for humans and AI to read, and expensive in tokens. Relativist is the exemplar repo, so the whole SDD corpus is consumed into KB nodes (standard design §7.6.1) and the old format is discarded from the live tree. Git history plus an archive tag keeps every word.

**Shape** (Pillar 6 of the standard design): the Knowledge Base is a graph, LLM-first, with a Starlight site for human readers.

**Inherited:** the 2026-06 LLM-native design (frontmatter, catalog) and the dependency structure the specs already declare. About 95 of 97 source files cite a SPEC, so the code↔knowledge links exist and must be carried over.

**No graph database:** the corpus is already structured; LightRAG, GraphRAG and Graphiti need extraction LLMs and do not fit the machine.

**Node types:**
- concept: what and why, including theory
- contract: an externally observable promise (wire format, public API, CLI, file formats)
- invariant: a property that must always hold, linked to the test that checks it
- decision: ADR, MADR 4.0
- guide: how-to and operations
- module
- source

**Edges:** `depends_on`, `defines`, `explains`, `implements`, `verifies`, `decides`, `supersedes`, `links_to`, `see_also`. Each carries file:line and provenance (declared / extracted / inferred).

Retired SPEC IDs survive only as `aliases` on the replacing nodes, so the ~1,731 `SPEC-NN` references in code keep resolving until rewritten.
