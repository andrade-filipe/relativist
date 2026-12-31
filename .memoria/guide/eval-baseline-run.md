---
type: guide
description: "Adapters, campaign files, kernel fix, pilot, then baseline: agents prepare and dry-run, only the maintainer approves and starts paid runs."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L226-L263" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

All are bucket A: none changes a file agents read.

1. **Adapters (E7, private repo):** Claude Code (built into Harbor) and the control mini-swe-agent, versions pinned. No model call; the pilot is the first real call, replacing the design's separate smoke run. Record which instruction files each harness reads; a control that reads none measures drift, not a package. Done: a dry run lists both cells with pinned versions and starts nothing.
2. **Campaign files (E9, private repo):** `pilot` (6 runs), `baseline`, `change-gate` (≥30 tasks, 5 trials, two arms interleaved), weekly drift (control only), monthly rotation; nightly smoke only with a local model. Trials and arms follow decision 13. Weekly and monthly files are written but not run; before the first, the maintainer says who starts it and when. Done: `uv run shared/campaign.py dry-run <file>` prints the table and exits 2 (blocked) for every paid cell without approval.
3. **Kernel (maintainer):** WSL2 kernel 6.6.87.2 lacks `CONFIG_NFT_FIB_INET`, so Harbor on Docker refuses network isolation; a newer kernel is the likely fix. Running without isolation is not a fallback. Done: `zcat /proc/config.gz | grep CONFIG_NFT_FIB_INET` prints `=m` or `=y` and an isolated task starts with no model.
4. **Pilot:** pick 3 merged tasks of approved kinds. An agent prepares one message (command, 6 runs, estimated cost, spend cap); the maintainer approves and types the command; an agent reports cost, time and disk per run, projected to the baseline and one gate. Done: 6 of 6 have a result and the table exists. Tooling failure: fix, ask for a new OK, repeat.
5. **Baseline:** 30 tasks × 5 trials × 2 cells = 300 runs at defaults. Leak check (task 1) clean for every task or exclusions recorded; record the variant commit; show projected cost; maintainer approves and starts. Done: a result with its interval for ≥30 tasks, and `docs/current-phase.md` gives number, date and commit.
