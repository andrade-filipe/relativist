---
type: rule
description: "When sources disagree, code (`relativist-core`, `relativist-cli`) beats specs, which beat `docs/_archive/`; a doc that disagrees with the code is the one to fix."
sources: [{ resource: "90037db:.claude/skills/doc-curator/SKILL.md#L1-L16,L17-L87" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. **Code** (`relativist-core`, `relativist-cli`): the living truth. If a doc disagrees with it, the code wins; fix the doc.
2. **Specs** (`docs/specs/`): define intent and the invariants (SPEC-01: T/D/I/G). A reference, not a gate.
3. **Archive** (`docs/_archive/`): frozen, read-only history. Never cite it as current behaviour.

Verify claims against the code before writing them, and point to the canonical doc instead of restating it.
