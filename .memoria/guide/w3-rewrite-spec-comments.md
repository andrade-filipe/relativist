---
type: guide
description: "M7 rewrites the SPEC-NN code comments only after P3, one PR per module group, with no behaviour change."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L414-L451" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:32Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Waits for P3, since node ids help only then. At planning, 1,634 lines in 96 source files cited `SPEC-NN`; tests cite it too.

Run the script per module group, one PR each. Fix the listed references by hand; strings go in their own PR. No behaviour change.

Done when `grep -rE 'SPEC-[0-9]{2}' relativist-core relativist-cli --include='*.rs' | wc -l` prints `0` (1,818 at planning), or the PR gives a reason for each one left.
