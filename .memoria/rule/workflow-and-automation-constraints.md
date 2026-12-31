---
type: rule
description: "Partly out of date, open the note: Pin every Action by full SHA with least privilege and zizmor clean; cross-repo automations live only in `.github`, never on fork events; public repos say nothing about the maintainer's employer."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L1-L38" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:54Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:54Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** Not every `uses:` is pinned by SHA: the line's reusable workflows are called at `@main` (.github/workflows/pr.yml:11, after.yml:10, approved.yml:8, author.yml:17, tasks.yml:20).

- Branches `feature/w1-<slug>` from `develop` (Relativist) or `main` (`.github`); PRs only; the maintainer merges.
- "The maintainer merges" into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass (`main` and what cannot be undone still wait for the owner).
- Every Action pinned by full SHA with a `# vX.Y.Z` comment; `permissions:` least privilege per job; `zizmor` clean.
- Cross-repo automations run only in `andrade-filipe/.github`, only on `schedule` / `workflow_dispatch`, never on fork events; they hold the only Project token, as a repo secret.
- Bulk issue operations (label sync, backlog migration) run **dry-run first** and are idempotent (`<!-- src: … -->` markers).
- Public repos: nothing about the maintainer's employer, clients or private products.
- The Definition of Ready (design §7.1) is what `intake` enforces; no W1 task weakens it.
