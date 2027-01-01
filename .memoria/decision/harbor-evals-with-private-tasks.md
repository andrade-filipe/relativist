---
type: decision
description: "Partly out of date, open the note: Evals use pinned Harbor (plan B Inspect AI) with tasks in a private repo, one-commit and offline, because agents fetch upstream fixes and mine .git."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L226-L257" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** Harness evals are no longer mandatory for a harness change, which merges on the three required checks, plus the maintainer's approval on CODEOWNERS paths (docs/MAINTAINER-GITHUB-SETUP.md §4.3, .github/CODEOWNERS).

Two mandatory, different things: **product benchmarks** (is Relativist getting slower? deterministic, in CI) and **harness evals** (does a change to rules, skills, hooks, tools or model make agents better or worse at real Relativist tasks? harness- and model-agnostic, R2).

- Runner: **Harbor** (Apache-2.0, pinned; adapters for claude-code, codex, opencode, goose, aider, hermes, mini-swe-agent; custom harnesses plug in as `module:Class`). Plan B: Inspect AI + inspect_swe.
- Tasks live in a **private** repo (`evals`, one folder per project): Relativist is public, and agents fetched the upstream fix online in 57% of trajectories in one 2026 study, and mine `.git`.
- Each run uses a one-commit repo, no network, and a held-out private split.
