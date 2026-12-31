---
type: guide
description: "After the v1 runs, fill `manifest.md` with provenance, hardware and sha256s, triage CV > 0.15, commit the locked folder and bump the TCC submodule."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/v1-local-baseline.md#L144-L243" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:43Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. Fill the ~15 `<FILL>` fields of `manifest.md`: `git rev-parse v0.10.0-bench`, `rustc --version`, start/end from `/tmp/v1_baseline.log`; on Windows 11 `systeminfo | grep -E "OS Name|OS Version|System Model"`, `wmic cpu get name`, `wmic cpu get NumberOfCores,NumberOfLogicalProcessors`, `wmic memorychip get capacity`, `docker --version`; `sha256sum` of each `phase*_*.csv`; `wc -l` of each `phase{1,2}_*.csv`.
2. `python3 reproduce_article/scripts/cv_triage.py` writes `cv_triage.md` (in the locked folder) with rows of CV > 0.15; set each to keep/rerun/exclude.
3. `git add reproduce_article/results/locked/v1_local_baseline/`, commit `data: freeze v1_local_baseline snapshot` with: Phase 1 lenient and strict row counts and 0 `correct=false`; Phase 2 329 detail rows (40 configs × 10 reps + 8 sequential, as worded in the template) and 0 `correct=false`; tag and SHA; model, cores/threads, RAM, Windows 11; campaign window; "sha256 checksums in manifest.md". Then `git push origin main`.
4. In the parent TCC repo: `git add codigo/relativist`, commit `Sync Relativist submodule: v1_local_baseline snapshot frozen`, push `origin main`.

**Reproduce elsewhere (optional):** `git fetch origin && git checkout v0.10.0-bench`, `cargo build --release`, `bash reproduce_article/scripts/reproduce_local_baseline.sh`. It runs Phase 1 + 2 into `reproduce_article/results/reproduction/<date>/` and writes `comparison.md` against the reference. Wall-clock will differ; structural columns **must match exactly**.
