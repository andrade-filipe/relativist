---
type: guide
description: "`reproduce_article/scripts/reproduce_local_baseline.sh --phase=1` (or `--phase=2`) reruns the baseline; read `comparison.md` by hand, because the script does not fail on a row-count or `correct=true` mismatch."
sources: [{ resource: "90037db:reproduce_article/README.md#L58-L111" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:23:05Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:38Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Run from anywhere inside the repo (scripts resolve the root):
1. `cargo build --release`
2. `bash reproduce_article/scripts/reproduce_local_baseline.sh --dry-run`
3. `... --phase=1` (in-process)
4. `... --phase=2` (Docker/TCP, Docker must be running)

Use the `=`. The form with a space, which the README gives (`... --phase 1`, `... --phase 2`) and the script's usage line repeats, does not work: `reproduce_article/scripts/reproduce_local_baseline.sh --phase 1|2` stops with `Unknown arg: 1` (or `2`) and exits 1, because the `shift` inside the argument loop does not skip the value.

Output goes to `reproduce_article/results/reproduction/<DATE>/` (gitignored) with a `comparison.md` against the frozen reference. Row counts and `correct=true` ratios MUST match exactly; a mismatch is a blocker. The script does not enforce that: it only writes `DIFF` or `MISSING` in `comparison.md` and does not exit with an error for it, although the README says it fails. Read the report by hand.
