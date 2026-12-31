---
type: guide
description: "Partly out of date, open the note: Run the W6 release-plz spike only on a public sandbox copy, disabling tag-triggered workflows before pushing tags, or a sandbox tag overwrites the real GHCR image."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L112-L143" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:27Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:27Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** There is no `ci.yml` any more and `develop` is the default branch; what gates a PR into `develop` is `line / check`, `line / guard` and `line / review`, while `main` asks for one approval and no status checks (`.github/workflows/pr.yml`, `docs/MAINTAINER-GITHUB-SETUP.md` §4.3–4.4).

This is a W6 plan (ADR 0002). Nothing is built in W1.

The sandbox is `andrade-filipe/relativist-release-sandbox`, made from `main` with all tags and `develop`, so no real tag, release or `develop` change is touched.

**Why public:** the real repo is public, Actions are free there, and rulesets and required checks are enforced. Enforcement on a private repo of a free personal account is **not verified** (GitHub's plans page is silent), so S4 and S5 could pass vacuously.

In a clone of the real repo, add the sandbox as a new remote. Do not use `--mirror`: it sends `refs/pull/*`, which GitHub rejects.

1. `gh repo create andrade-filipe/relativist-release-sandbox --public`
2. Push `main` first so it becomes the default: `git push sandbox origin/main:refs/heads/main origin/develop:refs/heads/develop`
3. Confirm `gh repo view andrade-filipe/relativist-release-sandbox --json defaultBranchRef` says `main`. If not, run `gh repo edit andrade-filipe/relativist-release-sandbox --default-branch main` and check again. `ci.yml` runs on pushes to `main` and `develop`, and scheduled workflows start; both are free on a public repo.
4. Find tag-triggered workflows with `grep -n -A3 '^on:' .github/workflows/*.yml` (today `release.yml`, `docker.yml`). Disable each with `gh workflow disable <file> -R andrade-filipe/relativist-release-sandbox`.
5. Only then `git push sandbox --tags`. `docker.yml` hard-codes `ghcr.io/andrade-filipe/relativist:<tag>` and `:latest`, so it stays disabled through S5.
6. Recreate the `v*` tag ruleset (rulesets are not copied; a `creation` rule would block the tag push of step 5, so create it after).

The sandbox gets the same `branch-policy.yml`, required checks and `v*` ruleset, with the machine account (D2) as a write collaborator. Pin `release-plz` to one version and record it in the spike notes.

**Every S step targets the sandbox.** The setup clone's `origin` is the real repo, so run S0–S8 in a fresh clone (`gh repo clone andrade-filipe/relativist-release-sandbox`), and give every `gh` command `-R andrade-filipe/relativist-release-sandbox`.
