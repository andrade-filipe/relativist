---
type: idea
description: "Partly out of date, open the note: CI repair order: revive Extended Tests after a full local `cargo test`, pin and audit Actions, then move common jobs to reusable workflows; the main work is on `develop` (#46, #48, #53)."
serve_quando: ["A scheduled test tier keeps failing, or my workflows use unpinned actions and broad permissions, or each repo copies the same CI jobs."]
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L298-L310" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:26Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:26Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `ci.yml` and the `rust-ci.yml` caller are gone: `.github/workflows/pr.yml` calls `line-gate.yml`, which runs `./check.sh` (`check.sh`), and `develop` is now the default branch, so the weekly Extended Tests schedule no longer waits for `main` (`docs/MAINTAINER-GITHUB-SETUP.md` §4.4).

Slices C1–C3 and C8 of the design of 2026-12-17, which is approved. The main work of C1–C3 is on `develop`.

- **C1** (agent), as planned: find why Extended Tests failed 16/16, running full `cargo test` locally first (the baseline only ran `--lib`); revive it on a schedule; remove the phantom `docker-bench-smoke.yml` registration; drop the redundant `stable` toolchain install (rustup already honours `rust-toolchain.toml`). Done: Extended Tests green on `workflow_dispatch`.
  - In place (#46): `extended-tests.yml` runs weekly (Mondays 06:00 UTC) and on `workflow_dispatch`, and the `stable` toolchain install is gone. The scheduled runs stay red until `main` gets the fix (`docs/current-phase.md`, 2026-12-25).
- **C2** (agent), as planned: pin every action by SHA (`pinact`), `zizmor` audit in CI, least-privilege `permissions:` per job, `harden-runner` optional. Done: `zizmor .github/workflows` clean.
  - In place (#48): actions pinned by SHA and least-privilege permissions. No workflow file in this repository has a `zizmor` or `harden-runner` step.
- **C3** (agent), as planned: common jobs become reusable workflows in `andrade-filipe/.github` (`rust-ci.yml`, `rust-security.yml`, `rust-release.yml`), called by SHA. Done: `ci.yml` is a thin caller.
  - In place (#53): `ci.yml` is a thin caller of the shared `rust-ci.yml`, pinned by SHA. No workflow here calls `rust-security.yml` or `rust-release.yml`.
- **C8, OpenSSF Scorecard: cut.** A badge that feeds no gate, dashboard or eval.
