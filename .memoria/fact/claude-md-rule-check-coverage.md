---
type: fact
description: "At e7603e5 (2026-12-24), of CLAUDE.md's 29 rules 7 were enforced, 7 partly or only reported, 15 unchecked; four can never be machine-checked."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L10-L35,L74-L80" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:34Z" }
---
- proven-by: [check](../fonte/conferencia.md)

A rule that nobody checks is a wish.

| State | Count | Rules |
|---|---|---|
| Something stops a violation | 7 | 1, 2, 3, 7, 8, 9, 21 |
| Checked in part, or only reported | 7 | 5, 6, 11, 12, 14, 24, 28 |
| Nothing checks it | 15 | 4, 10, 13, 15, 16, 17, 18, 19, 20, 22, 23, 25, 26, 27, 29 |

- Rules 20, 22, 26, 27 cannot be machine-checked; 5, 6, 17, 18 only in part.
- Layers: **Required** blocks merge; **Informative** reports, never blocks; **Hook** runs on the developer's or agent's machine before CI.
- SG (CI's command) = `semgrep scan --config .semgrep --error --metrics=off --max-target-bytes 0 .`
- CL = `cargo clippy --all-targets --all-features -- -D warnings`
- Excluded from the table as facts, not rules (facts go stale, several have): overview, spec list, module map, key-file list, and the note that full `cargo test` is optional.
