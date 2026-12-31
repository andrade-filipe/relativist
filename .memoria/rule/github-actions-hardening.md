---
type: rule
description: "Partly out of date, open the note: Pin actions by full SHA with a version comment, least privilege per job, no write token in jobs running PR code, no ${{ }} inside run:, and zizmor clean."
sources: [{ resource: "90037db:.coderabbit.yaml#L1-L114" }, { resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L34-L66" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:10Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The line's reusable workflows are called at `@main` rather than pinned by full SHA, some with write permissions (.github/workflows/pr.yml, after.yml, approved.yml, author.yml, tasks.yml).

- Pin actions by full commit SHA with a `# vX.Y.Z` comment.
- `permissions:` least privilege per **job** (there are no step permissions).
- A job that runs pull-request code never holds a write token.
- Never interpolate `${{ }}` inside `run:`; pass it through `env:`.
- `zizmor .github/workflows` is clean.
- Informative jobs (Q4, Q5, K1's report) never fail a PR for a finding, only on their own breakage.
- Fork PRs get no write token: they write the job summary only, never a comment.
