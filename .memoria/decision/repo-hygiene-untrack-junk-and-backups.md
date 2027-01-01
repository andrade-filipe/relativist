---
type: decision
description: "Regenerable outputs and `results/` backup copies are not tracked, because backups are editor/run leftovers and not evidence."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-25-open-source-launch-readiness-design.md#L50-L82" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

From the launch-readiness design (2026-06-25).

- `.gitignore`: `data/`, `logs/`, `target/`, `*.log`, `__pycache__/`, `results/*.bak`, `results/*.before_*`, `results/*.pre_*`.
- Remove the stale `results/*.bak`, `.before_*`, `.pre_*` copies from tracking.
- `.env` must stay untracked (it was, at the time).
- Planned deletions of untracked root files: `texput.log` (LaTeX log) and `prompt.txt` (the task's prompt, deleted at the end).
- `USAGE_GUIDE.md` was a legacy redirect stub: fold into docs, then remove or keep as a one-line pointer.
