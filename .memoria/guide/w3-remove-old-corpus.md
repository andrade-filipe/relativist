---
type: guide
description: "Partly out of date, open the note: M8 plan to delete docs/specs and docs/_archive, with links fixed in a first PR and deletion in a second; its condition on P3's eval verdict (not \"worse\") comes from the evals gate, a rule only until 2026-12."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L414-L451" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `docs/specs/` and `docs/_archive/` are still there, but `.github/CODEOWNERS` now lists only the files that judge changes, and the tree's workflows and `check.sh` have no frozen-paths check to take `docs/_archive` out of; the freeze is stated in `AGENTS.md`.

M8: remove the old corpus (Task 24 of the W3 plan).

The plan needs P3's verdict to be *better* or *inconclusive*, never *worse*.
That a harness change must pass the evals gate was the rule until 2026-12; now GitHub merges into `develop` once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.

1. `git ls-remote --tags origin sdd-archive-2026-12` prints a line (it did at planning).
2. PR 1 fixes links in the root docs, `CODEOWNERS` and 15 live docs.
3. PR 2 deletes, and takes `docs/_archive` out of the frozen-paths check. Article manifests keep dead links: add a line in `docs/kb/README.md` pointing to the tag.

Done when `test ! -d docs/specs && test ! -d docs/_archive && echo gone` prints `gone`, and CI is green.
