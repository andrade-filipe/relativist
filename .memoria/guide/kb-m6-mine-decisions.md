---
type: guide
description: "M6 first PRs a candidate list the maintainer marks, then ≤5 short records per PR; verify with lychee and by matching the link count to the \"keep\" count, since lychee passes on zero links."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L353-L390" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:32Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Class A in the plan: no agent file points at `docs/adr/`. The archive has 1,150 files: search it, never read it whole.

- PR 1: candidate list (decision, source file, proof in today's code). The maintainer marks what stays.
- Next PRs: ≤5 short records each. Skip what a node already says. Cover the six code comments that point into `docs/_archive/`.
- Done when every "keep" item links to an existing file: `lychee --offline <list>` exits 0 **and** the number of record links equals the number of "keep" items. Put both numbers in the PR.
