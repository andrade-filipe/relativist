---
type: rule
description: "Source of truth is the code, then specs for intent and invariants, then `_archive/` as frozen history; when docs and code disagree, fix the doc."
sources: [{ resource: "90037db:docs/README.md#L12-L55" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:40Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. The code (`relativist-core`, `relativist-cli`) is the living truth.
2. The specs (`docs/specs/README.md`) define intent and invariants.
3. `docs/_archive/` holds frozen history.

When docs and code disagree, the code wins: fix the doc.
