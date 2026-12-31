---
type: fact
description: "Rounds, bytes, interaction counts and `correct` reproduce exactly; wall-clock columns are non-deterministic and are not compared."
sources: [{ resource: "90037db:reproduce_article/README.md#L58-L111" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:54Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:38Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **Exact:** `rounds`, `bytes_sent`, `bytes_received`, interaction counts, `correct`.
- **Not compared (hardware-dependent):** `wall_clock_secs`, `mean`, `median`, `cv`.
- **Reference:** tag `v0.10.0-bench` (v1); the post-D-012 commit for the v2 canonical baseline.
- **Integrity:** SHA-256 checksums, whose place depends on the campaign under `results/locked/`; LF pinned via `.gitattributes`. The README says they are per file in each `<campaign>/MANIFEST.md`, but what is there is:
  - `v1_local_baseline/manifest.md` (lowercase name): the nine final `phase1_*` and `phase2_*` CSVs.
  - `MANIFEST.md` of `v2_d011_final_baseline_2026-05-04` and `v2_post_d012_baseline_2026-05-05`: `summary.csv`, `detail.csv`, `rounds.csv` and `run.log`.
  - `v2_stress_curve_2026-05-15_docker` and `v2_stress_curve_2026-05-15_optC`: a separate `checksums.sha256` covering the files in `raw/`; their `MANIFEST.md` only lists that file.
  - `v2_pre_fix_baseline_2026-05-04`: no checksums recorded.
