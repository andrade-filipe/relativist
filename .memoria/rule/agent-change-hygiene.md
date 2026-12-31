---
type: rule
description: "W0 plan constraints: pathspec commits, one heavy cargo command at a time on 4 cores, nothing private in the public repo; its maintainer-only develop merge ended 2026-12."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L1-L46" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The source states these as Global Constraints of the W0 plan (`docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md`), not as repository-wide rules:

- Never push to or merge into `develop` or `main`: the maintainer merges. For `develop`, maintainer-only merging was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass. `main` and what cannot be undone still wait for the owner.
- Commit with pathspec: `git commit -m "…" -- <paths>`; Conventional Commits; no force push.
- Heavy commands run one at a time on 4 cores (`taskset -c 0-3 cargo <cmd>`; the laptop has about 4 useful cores).
- Public repo: nothing about the maintainer's employer, clients or other private products in code, commits or PR text.
- Branches `feature/w0-<slug>` from `origin/develop`, PR into `develop`.
- No new dependency in W0.
- Every PR body says **Showcase?** no (no UI) and **Live tracking?** no (W4 owns observability).
