---
type: decision
description: "Partly out of date, open the note: Semgrep has replaced the grep lint steps and its project rules block in CI; still planned: clippy enforcing the coding standards, machete in CI, and semver-checks after the crates.io decision."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L85-L132" }, { resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L278-L297" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `ci.yml` and the shared `rust-ci.yml` are no longer used: the `semgrep` step of `./check.sh` runs only the project rules in `.semgrep/`, and the informational `p/rust` pack was dropped (`check.sh`).

SAST, clippy and unused deps (Q6 in place, Q7 and Q8 planned):

- **Q6** (agent), planned on 2026-12-17: semgrep (or Opengrep) with `p/rust` plus project rules; the ad-hoc SPEC-22 grep lints become semgrep rules whose messages teach. The W1 plan (2026-12-18) had it informative first. Triage the 18 baseline findings (in their issue). Done: semgrep job green, the two grep steps gone from `ci.yml`.
  - In place now: `ci.yml` turns semgrep on in the shared `rust-ci.yml` with the project rules in `.semgrep/` (`spec22.yml`, `core.yml`, `crates.yml`). They have replaced the two grep steps (#53), and they block. Only the `p/rust` registry pack is informational, until the baseline is triaged.
- **Q7** (approval, may touch many files): `unwrap_used`, `expect_used`, `print_stdout`, `undocumented_unsafe_blocks` as `deny` in production code, `#[cfg(test)]` exempt. Done: `cargo clippy` enforces "no `unwrap()` in production".
- **Q8** (agent): `cargo machete` in CI (confirm the 4 findings; some are feature-gated). `cargo semver-checks` **only after** the crates.io decision (C7). Done: machete job green.
