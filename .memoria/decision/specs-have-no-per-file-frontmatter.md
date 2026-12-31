---
type: decision
description: "The specs carry no YAML frontmatter because they already have IDs and formal headers; they are catalogued through the docs/specs/README.md index."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-26-llm-native-documentation-design.md#L153-L176" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:16Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:19Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Decided in the LLM-native documentation design (2026-06-26).

- The design planned `docs/specs/README.md` as an index of id → title → module → status → keywords. The index in place has the columns ID, Title, Module(s), Owns and Status; "Owns" is missing from the operations and v2 table (SPEC-15 to SPEC-27), and there is no keywords column.
- No per-file frontmatter on the 28 specs: they already carry IDs and formal headers.
- Frontmatter applies to the live narrative docs (architecture, theory, guides, reference, benchmarks, operations, roadmap, theory-bridge), not to specs or archived files.
