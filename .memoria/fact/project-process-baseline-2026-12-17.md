---
type: fact
description: "On 2026-12-17 CI's required gate was green, but Extended Tests had failed 16/16 unnoticed, 0 of 28 PRs were reviewed and Dependabot PRs sat up to 167 days."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L64-L92" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Required CI gate (`ci.yml`): ~3 min, green.
- `Extended Tests` workflow: failed 16/16 runs (Jul–Oct), then disabled for inactivity; nobody noticed.
- Dependabot: 7 PRs open up to 167 days, 3 rustls alerts, update job stopped 2026-09-25.
- Review: the branch rule needs 1 approval, impossible for a solo maintainer, so admin bypass.
- 0 issues, milestones or discussions; the plan lives in `docs/roadmap.md` and `docs/reference/next-steps.md`.
- Harness evals: none; `.claude/**/runs/*.yaml` are skill-emission logs, not agent evals.
- Docs: ~66 live docs with frontmatter, 28 specs with `Depends on:`, ~1,631 code lines citing `SPEC-NN`: the graph already exists in the files.
