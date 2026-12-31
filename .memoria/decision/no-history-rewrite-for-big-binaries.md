---
type: decision
description: "In the 2026-06 launch reorganization big binaries were relocated with `git mv`, without rewriting history: no `filter-repo`, no force-push; history rewrite and LFS migration were deferred (\"not now\"), not ruled out for good."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-25-open-source-launch-readiness-design.md#L50-L82,L178-L194" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:41Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:37Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Author's decision (2026-06-25), chosen as the safe option.

- `git mv` renames reuse blobs, so there is no new bloat and history follows the files.
- Future regenerable outputs go in `.gitignore`.
- Rejected for this effort: `filter-repo` and force-push. History rewrite and LFS migration are out of scope ("not now").
