---
type: fact
description: "Partly out of date, open the note: 3 of the 6 files in `reproduce_article/results/extended/v1_stress/` fail their own `checksums.sha256`, and the frozen v1 branch is 20 commits past tag `v0.10.0-bench`."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L268-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** CLAUDE.md now only imports AGENTS.md, so the freeze of `reproduce_article/` is in the "Never" section of AGENTS.md, and the pairing of the frozen branch with tag `v0.10.0-bench` is in docs/MAINTAINER-GITHUB-SETUP.md.

- `CLAUDE.md:17` freezes all of `reproduce_article/`; line 110 freezes "the data".
- In `results/extended/v1_stress/`, 3 of the 6 files (`phase2_stress_*.csv`) do not match `checksums.sha256`. `phase2_stress_detail.csv` has had the same content since the first commit that holds it (`6a3dc98`), so that recorded sum was never right in git.
- The other two checksum files pass (171 and 142 files).
- `CLAUDE.md:12` pairs the frozen branch with the tag `v0.10.0-bench`; the branch is 20 commits past the tag.
