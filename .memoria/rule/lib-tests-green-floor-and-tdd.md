---
type: rule
description: "Partly out of date, open the note: Keep `cargo test --lib` green, write the failing test first with core behaviour unit-tested in the library; no check counts tests against the floor."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L36-L56" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:26Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:26Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The library tests run through the `test` steps of `./check.sh` under `line / check`, not `ci.yml`/`rust-ci.yml`, and `line / guard` now checks for lost or silenced tests (`check.sh`, `CONTRIBUTING.md` "Review").

[ran] means the command was run for the source page and gave that result; [not run] proofs were skipped because cargo and semgrep were out of bounds while a benchmark was running.

- **Green** (CLAUDE.md L15, L25, L116): `ci.yml:37-46` → `rust-ci.yml:119-124` (`nextest run` at line 123), second feature column `ci.yml:52-62`, in the aggregator job `Check, Lint, Test, Build` (job `check`, `ci.yml:156-168` as of 2026-12-26) that branch protection requires. Proof by breaking an assertion in `reduction/engine.rs` → `gate / tests (nextest)` red [not run].
- **690-test floor** (L15, L116): nothing counts tests, and 690 protects nothing because CI runs 1734. Planned T1: compare the JUnit count with a committed floor, informative then required; the floor must be edited when tests are removed on purpose. Its grep on the report of CI run 51441170168 gives `1734` [ran]; floor 1735 should turn the job red [not run].
- **TDD** (L15, L116): partly covered by `mutants.yml:61` (mutants on changed core lines), the `coverage.yml` report and a PR template checkbox. PR #72 weakened one assertion and got "Missed mutants (3)", score 40% [ran: PR read]. Order cannot be seen after a squash: tools show the test bites, not that it came first; the reviewer checks. Possible later promotion of core diff mutants after green weeks.
- **Library unit test for core, engine, invariants** (L116): the mutation job runs `--lib` only (`.cargo/mutants.toml:15`), so behaviour tested only in `tests/` shows as a missed mutant (informative). Covers `net`, `reduction`, `partition`, `merge` only. Proof (move a core test to `tests/`, touch its line) [not run].

`rust-ci.yml` is the shared workflow in `andrade-filipe/.github`, read at `4925b95`.

Check: lib test job exists; T1 test-count floor against the JUnit report is still to be written.
