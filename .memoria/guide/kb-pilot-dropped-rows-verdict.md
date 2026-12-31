---
type: guide
description: "Close the KB pilot review (M3) by recording one `- M3 verdict SPEC-02/R5: agreed, <date>` (or `restore`) line per `dropped` ledger row (7) in pilot-report.md and restoring rejected facts."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L264-L307" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

PR #45 records the maintainer's approval of the node format (2026-12-18) and says the verdict on the `dropped` rows is still open. As of the plan of 2026-12-24 it was pending.

1. List the rows: `grep ',dropped,' docs/kb/_migration/ledger.csv` (7 rows).
2. The maintainer agrees, or says what must come back.
3. An agent records one line per row in `docs/kb/_migration/pilot-report.md`: `- M3 verdict SPEC-02/R5: agreed, <date>` (or `restore`), and restores any rejected fact.

Done when this prints `7`, and the 7 ids are those listed in step 1:

```bash
grep -oE '^- M3 verdict SPEC-[0-9]{2}/R[0-9]+: (agreed|restore)' docs/kb/_migration/pilot-report.md | sort -u | wc -l
```
