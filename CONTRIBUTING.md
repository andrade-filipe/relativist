# Contributing to Relativist

Thanks for your interest in Relativist! This project is a research artifact (a
Computer Science thesis / TCC) that is now open source. Contributions — bug
reports, fixes, tests, docs, and well-scoped features — are welcome.

Please also read [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md),
[`CODING_STANDARDS.md`](CODING_STANDARDS.md), and [`GOVERNANCE.md`](GOVERNANCE.md).

## Ways to contribute

### Report a bug

1. Search [existing issues](../../issues) first.
2. Open a new issue with the bug template: steps to reproduce (a minimal
   `.bin`/`.ic` net or command line is ideal), expected vs. actual behavior, and
   your environment (OS, Rust version, feature flags).

### Suggest a feature

1. Open an issue with the feature template. Describe the use case and why it
   matters.
2. For anything that touches the model (the six interaction rules, the
   partition/merge protocol, the SPEC-01 invariants, or the `reduce_all ≅
   run_grid` contract), **discuss in the issue before coding** — these are
   weighed for research integrity, not just code quality (see `GOVERNANCE.md`).

### Submit code

1. Fork the repo.
2. Branch from the active development branch (`develop`, **not** `main`):
   `git checkout -b feature/your-feature develop`.
3. Write the failing test, then the change (below).
4. Keep `./check.sh` green (below) with **zero test regressions**.
5. Commit with [Conventional Commits](https://www.conventionalcommits.org/):
   `type(scope): description` — e.g. `feat(partition): add topology-aware
   strategy`. Types: `feat`, `fix`, `docs`, `refactor`, `test`, `perf`, `ci`,
   `chore`, `build`, `revert`. Scopes are module names (`net`, `reduction`,
   `partition`, `merge`, `protocol`, `bench`, …).
6. Open a PR against `develop`. (`main` receives changes via the
   `develop → main` integration cadence.)

### Branch model (GitFlow-lite)

- **`main`** — production/release. **`develop`** — integration. **`v1-feature-complete`** — frozen archive.
- Branch names must be `<type>/<description>`: `feature/`, `fix/`, `chore/`, `docs/`,
  `refactor/`, `test/`, `perf/`, `ci/`, `build/` (and `release/`, `hotfix/` for maintainers).
- Feature work PRs into **`develop`**. Only `develop`, `release/*`, or `hotfix/*` may PR into **`main`**.
- The `branch-policy` check says when a branch name, a target branch or a PR title is off. (Dependabot
  PRs are exempt.)
- What GitHub requires before a PR enters `develop` is in [Review](#review).

## Test-Driven Development (required)

Relativist is built **test-first, and stays that way.** Every behavioral change
follows **red → green → refactor**:

1. **Red** — write a failing test that pins the behavior you want.
2. **Green** — write the minimum production code to make it pass.
3. **Refactor** — clean up with the test green.

Why it's non-negotiable here: the project's claim is *correctness* (the reduction
engine and the fundamental property G1, `reduce_all ≅ run_grid`). As contributors
add new encoders, strategies, and transports, TDD is what keeps that claim true.

- **Where the test goes** decides the tier (see [`docs/TESTING.md`](docs/TESTING.md)):
  core engine / distribution / invariant behavior → a **library unit test** in the
  relevant `src/` module, so it runs in the required check. New
  example codecs, benchmarks, or e2e smokes → an integration test under `tests/`.
- A PR that adds behavior without a test that would have failed before it is **not
  ready** — reviewers look for the test-first evidence.

## The pull request is the state of the work

Open it early, as a draft. Its description says what changed, what you ran and what
it answered, what nobody has checked yet, and what you decided alone. Whoever
continues the work, a person or an agent, reads that text and the branch, and
nothing else. The retired Spec-Driven Development process is archived, read-only,
under [`docs/_archive/`](docs/_archive/).

## The required check

```bash
./check.sh           # what CI requires; it passes before you open a pull request
./check.sh clippy    # only one step
```

It runs formatting, clippy, the library tests in their three feature columns, the
doctests, the project's semgrep rules, the dependency policy, the knowledge base
and the release build. Exit 0 is pass, 1 is fail, 2 is "could not judge": a tool is
missing, and the message says how to install it.

The library unit tests cover the reduction engine, partition/merge, the SPEC-01
invariants, and the fundamental property G1. The **optional** integration suite
(example codecs like Horner, the benchmark harness, end-to-end smokes) runs
non-blocking via `extended-tests.yml` (weekly / manual). Do not run it whole on your
machine: one of its tests asks for memory until the kernel kills something. Name the
file instead, `cargo test --test <name>`. The tiers and where to put a new test:
[`docs/TESTING.md`](docs/TESTING.md). Full code rules:
[`CODING_STANDARDS.md`](CODING_STANDARDS.md).

## Development setup

```bash
# Prerequisites: rustup, which installs the version pinned in rust-toolchain.toml; Docker optional for distributed tests
cargo build
./check.sh

# Run locally (simulated distribution)
cargo run --release -- local --workers 4 -i test.bin -o out.bin

# Distributed (two terminals)
cargo run --release -- coordinator --workers 2 --port 9000 -i test.bin -o out.bin
cargo run --release -- worker --coordinator localhost:9000
```

### Check the formatting before each commit (recommended)

The repo ships a `pre-commit` hook with one line, `./check.sh fmt`. Enable it once
per clone:

```bash
git config core.hooksPath .githooks
```

## Specs and invariants

The 28 specs in [`docs/specs/`](docs/specs/) document the design. They are
**reference**, not a per-change gate — but they remain the source of truth for
the formal claims. The load-bearing invariants are in
[`docs/specs/SPEC-01-invariantes.md`](docs/specs/SPEC-01-invariantes.md):

- **T1–T7** — theoretical invariants from Interaction Combinator theory
- **D1–D6** — distribution invariants for correct partitioned reduction
- **I1–I7** — implementation invariants for data-structure correctness
- **G1** — the fundamental property: `reduce_all(net) ≅ run_grid(net, n)`

Any change that can affect these must keep the tests that verify them green, and
should say which invariant it touches.

## Performance

Changes to core modules (`net`, `reduction`, `partition`, `merge`) should not
regress benchmark performance meaningfully. The frozen evidence and the scripts
to reproduce it live in [`reproduce_article/`](reproduce_article/).

## Review

Three checks decide what enters `develop`, and GitHub merges when all of them are green:

- **`line / check`** runs `./check.sh`.
- **`line / guard`** is plain code: the target branch, the size of the change (up to 800 lines
  of code), lost or silenced tests, secrets, and the files only the maintainer changes.
- **`line / review`** is a model that did not write the change, reads it with a clean context and
  tries to break what it promises.

A pull request from a fork runs the first two, never merges by itself, and waits for the
maintainer. This is a solo-maintained project, so that is best-effort; bug fixes are looked at
sooner than features. Thank you for contributing!

## License of contributions

By contributing, you agree that your contributions are licensed under the
project's [Apache License 2.0](LICENSE).
