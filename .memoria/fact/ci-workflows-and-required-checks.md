---
type: fact
description: "Only `ci.yml` (including its cargo-deny job) and `branch-policy.yml` are merge gates; `extended-tests.yml` must never be required."
sources: [{ resource: "90037db:docs/MAINTAINER-GITHUB-SETUP.md#L147-L201" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:27Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:27Z" }
status: deprecated
superseded_by: "../fact/what-enters-develop.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The required checks are `line / check` (runs `./check.sh`, including cargo-deny licenses, bans and sources), `line / guard` and `line / review` from `.github/workflows/pr.yml`; `ci.yml` is gone, `branch-policy` is not required, and `extended-tests.yml` is still not required (`docs/MAINTAINER-GITHUB-SETUP.md` §4.3, §5).

Test tiers are in `docs/TESTING.md`.

| Workflow | Trigger | Required? |
|---|---|---|
| `ci.yml` | push/PR to `main`, `develop` | yes: fmt, clippy, nextest `--lib`, doctests, semgrep, build (~3 min). Calls the shared `rust-ci.yml`; `Check, Lint, Test, Build` is its aggregator job |
| `branch-policy.yml` | PR | yes: GitFlow gate |
| `release.yml` | tag `v*` | n/a: binaries, `.deb`, GitHub Release |
| `docker.yml` | tag `v*` | n/a: publishes GHCR image |
| `extended-tests.yml` | weekly and manual | **no**: slow optional integration suite |

- To confirm the setup, open a throwaway PR into `develop` and see `ci` and `branch-policy` green.
- The `Dependencies (cargo-deny)` job of `ci.yml` is also to be required. It replaced the old `cargo audit` job: after its first run, rename the required check in branch protection, because the old name never reports again.
- The protection command recorded on 2026-06-26 lists only `Check, Lint, Test, Build` and `validate`, not cargo-deny.
