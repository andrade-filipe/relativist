---
type: decision
description: "Partly out of date, open the note: Planned stack: shared reusable workflows, `branch-policy.yml`, release-plz, cargo-dist and a non-root GHCR image; crates.io is undecided."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L600-L621" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `branch-policy.yml` is kept but is no longer required, since the required checks are `line / check`, `line / guard` and `line / review`, whose shared workflows `.github/workflows/pr.yml` calls at `@main` rather than by SHA (`docs/MAINTAINER-GITHUB-SETUP.md` §4.3 and §5).

| Tool | Use | License | Where | Wave | Status |
|---|---|---|---|---|---|
| GitHub Actions + reusable workflows from `andrade-filipe/.github` | paved road, called by SHA | — | CI | W1 | adopt |
| `branch-policy.yml` (GitFlow-lite) | branch naming and targets | own | required | — | keep |
| release-plz (`pr_branch_prefix = "release/"`, `publish = false`) | version bump, CHANGELOG, tag | MIT/Apache-2.0 | `main` | W6 (spike) | adopt |
| dist (cargo-dist) | Linux/macOS/Windows binaries and installers; replaces `release.yml` | MIT/Apache-2.0 | tag | W6 | adopt |
| Docker image on GHCR (`docker.yml`) | container distribution, non-root | — | tag | W6 | keep (harden) |
| crates.io | library publication | — | — | — | maintainer's decision (C7) |
