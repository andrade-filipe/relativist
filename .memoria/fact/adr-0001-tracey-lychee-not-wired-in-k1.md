---
type: fact
description: "ADR 0001 puts a tracey spike in K1, but the W2 plan (2026-12-19) deferred it to K8 as piece 3's Confirmation was not met in K1; adopted lychee is in no CI workflow (checked 2026-12-31)."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L125-L167" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **tracey:** ADR 0001 (`docs/adr/0001-kb-graph-adopt-or-build.md`) lists a K1 spike (`tracey query status && tracey query validate`) and a K8 gate. The W2 plan of 2026-12-19 directed K1 to report instead: "spike deferred to K8 — ADR 0001 Confirmation for piece 3 not met in K1".
- **lychee:** no workflow runs it (checked 2026-12-31). The plan asked for a K1 run only as evidence in the PR body: `lychee --offline --include-fragments docs/kb` (installed with `cargo binstall lychee`), stating whether local fragments resolve. The ADR still words that as not verified.
