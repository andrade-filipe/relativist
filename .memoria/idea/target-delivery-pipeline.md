---
type: idea
description: "Partly out of date, open the note: Target flow of the standard: issue with executable acceptance → Project → sandboxed agent PR → deterministic gates → review and merge → signed release → evals feeding failures back."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L144-L172" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The `needs-clarification` label was not retired: the intake workflow still applies it to issues with open assumptions or non-executable acceptance (`.github/workflows/intake.yml`).

1. **Issue** (form: problem, acceptance as commands, assumptions to confirm, autonomy lane). An intake action labels `needs-clarification` on an open assumption or non-executable acceptance.
2. **GitHub Project** (all repos): Status · Horizon · Area · Autonomy · Effort · AI cost. The maintainer applies `agent-ready` (= explicit OK, also for paid runs).
3. **Agent run** (any harness) in a sandbox → branch → PR (`Closes #N`).
4. **Gates, deterministic first** (layers in §7.10):
   - required on every PR: fmt, clippy, lib tests, deny (licenses/bans/sources), semgrep, branch-policy;
   - informative on PR: coverage delta, mutation on the diff, kb check (report mode);
   - scheduled: deny advisories (opens an issue), full core mutation, extended tests.
5. **Review**: AI (CodeRabbit), then human review and merge (maintainer).
6. **Release**: release-plz (changelog, tag, crates.io undecided) → dist binaries + GHCR image, signed, SBOM, provenance.
7. **Observability**: product (OTel → Grafana LGTM); agents (Claude Code OTel, Harbor ATIF).
8. **Evals**: harness change gate (Harbor), perf regressions (bench in CI), KB retrieval (hit@3). Every recurring failure becomes a rule, test, lint or eval task (P18).

The `needs-clarification` label, the mandatory harness change gate and maintainer-only merge into `develop` were rules until 2026-12; the first two were retired, and GitHub now merges into `develop` once required checks and an automatic review pass (`main` and what cannot be undone still wait for the owner).
