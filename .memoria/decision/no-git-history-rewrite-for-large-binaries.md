---
type: decision
description: "The large benchmark .bin files stay in git history; on 2026-06-25 the author chose a safe reorganization with git mv, with no filter-repo, force-push or LFS migration."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-25-open-source-launch-readiness-design.md#L83-L128,L129-L177" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
---
Author's decision (Filipe Andrade Nascimento, 2026-06-25): "Safe: reorganize, no rewrite".

- `git mv` reuses the blobs, so moving the frozen evidence to `reproduce_article/` did not increase clone size.
- The large `.bin` files remain in history, now under a reserved, documented path.
- Rejected for then: `filter-repo`, force-push and LFS migration ("not now").
- No secrets were found in the tree or `.env.example`, so no secret purge called for a rewrite.

Size measured before the reorganization: 3,283 tracked files. `results/` alone had 1,873 files, including about 500 MB+ of binary `.bin` baseline outputs (89 MB files × 3 baseline snapshots).
