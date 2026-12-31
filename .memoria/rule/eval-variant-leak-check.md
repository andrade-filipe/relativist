---
type: rule
description: "Scan overlaid harness text for what each task's fix added, since newer text can reveal the answer; a hit excludes the file from every arm or drops the task."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L189-L225" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Variant files come from today's `develop`, so text written after a task's base commit can describe its fix.

- Per task, a script lists overlaid text mentioning what the fix added.
- A hit excludes the file from every arm, baseline included, or drops the task; drop it when exclusion would remove a large part of a package. Record exclusions with the variant.
- The script prints tasks checked, files scanned and terms searched per task, and fails when any is 0. Read a task with no usable term by hand.
- P3 is the most exposed (only its arm is told to read the KB). Rerun for each package (Task 22).
