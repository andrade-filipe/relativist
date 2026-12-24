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
3. Develop using the **RPI workflow** (below).
4. Keep the gate green (below) with **zero test regressions**.
5. Commit with [Conventional Commits](https://www.conventionalcommits.org/):
   `type(scope): description` — e.g. `feat(partition): add topology-aware
   strategy`. Types: `feat`, `fix`, `docs`, `refactor`, `test`, `perf`, `ci`,
   `chore`, `build`, `revert`. Scopes are module names (`net`, `reduction`, `partition`, `merge`,
   `protocol`, `bench`, …).
6. Open a PR against `develop`. (`main` receives changes via the
   `develop → main` integration cadence.)

### Branch model (GitFlow-lite — enforced)

- **`main`** — production/release. **`develop`** — integration. **`v1-feature-complete`** — frozen archive.
- Branch names must be `<type>/<description>`: `feature/`, `fix/`, `chore/`, `docs/`,
  `refactor/`, `test/`, `perf/`, `ci/`, `build/` (and `release/`, `hotfix/` for maintainers).
- Feature work PRs into **`develop`**. Only `develop`, `release/*`, or `hotfix/*` may PR into **`main`**.
- This is **enforced by CI**: the `branch-policy` check rejects mis-named branches, PRs into
  `main` from a feature branch, and non–Conventional-Commit PR titles. A PR can't merge until it
  passes, the gate is green and one review approves it. (Dependabot PRs are exempt from the naming rules.)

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
  relevant `src/` module, so it runs in the required `cargo test --lib` gate. New
  example codecs, benchmarks, or e2e smokes → an integration test under `tests/`.
- A PR that adds behavior without a test that would have failed before it is **not
  ready** — reviewers look for the test-first evidence.
- For the *how* (Fake It / Triangulate / Obvious Implementation, Baby Steps, Test
  List, …), use the **`beck-tdd-pattern-family`** skill.

## The workflow: RPI (Research → Plan → Implement)

Relativist replaced its heavyweight Spec-Driven Development pipeline with **RPI**.
It is lighter and keeps changes focused — and the Implement phase is **TDD**
(above). The retired SDD process is archived, read-only, under
[`docs/_archive/`](docs/_archive/).

```
1. RESEARCH   — map the affected code + the relevant specs/docs.        -> docs/rpi/RESEARCH.md
2. PLAN       — write a surgical, testable plan (incl. how you verify). -> docs/rpi/PLAN.md
3. IMPLEMENT  — make the change TDD-style; run all gates green.         -> src/, tests/
   then update any living docs (a spec invariant, a reference page, ROADMAP).
```

You can run this manually, or use the three Claude Code agents in
[`.claude/agents/`](.claude/agents/) (`researcher`, `planner`, `implementer`).
Either way: research before planning, plan before coding, verify before opening
the PR. `docs/rpi/RESEARCH.md` and `docs/rpi/PLAN.md` are disposable working
notes (gitignored), not deliverables.

## The required gate (CI enforces these)

Every PR must pass the **essential** gate — fast, and the line CI defends:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --lib                             # core engine + G1 (~1700 unit tests)
```

`cargo test --lib` is the gate, not the full `cargo test`. The library unit tests
cover the reduction engine, partition/merge, the SPEC-01 invariants, and the
fundamental property G1. The **optional** integration suite (example codecs like
Horner, the benchmark harness, end-to-end smokes) runs non-blocking via
`extended-tests.yml` (weekly / manual) and with plain `cargo test` locally. The
two-tier strategy and where to put a new test: [`docs/TESTING.md`](docs/TESTING.md).

Enable the [pre-push hook](#enable-the-local-lint-gate-recommended) to run this
gate before every push. Full code rules: [`CODING_STANDARDS.md`](CODING_STANDARDS.md).

## Development setup

```bash
# Prerequisites: rustup, which installs the version pinned in rust-toolchain.toml; Docker optional for distributed tests
cargo build
cargo test --lib
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check

# Run locally (simulated distribution)
cargo run --release -- local --workers 4 -i test.bin -o out.bin

# Distributed (two terminals)
cargo run --release -- coordinator --workers 2 --port 9000 -i test.bin -o out.bin
cargo run --release -- worker --coordinator localhost:9000
```

### Enable the local lint gate (recommended)

The repo ships a `pre-push` hook that runs the three commands of the gate above
(fmt, clippy and the library tests), so a failure is caught before it turns your
PR red. Enable it once per clone:

```bash
git config core.hooksPath .githooks
```

(Emergency bypass: `git push --no-verify` — but CI still enforces it.)

## Specs and invariants

The 28 specs in [`docs/specs/`](docs/specs/) document the design. Under RPI they are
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

This is a solo-maintained project; reviews are best-effort. Bug fixes are looked
at sooner than features. All PRs need green CI: the check `Check, Lint, Test, Build`,
which covers the gate above and the rest of the list in [`docs/TESTING.md`](docs/TESTING.md),
with the library tests on the default features and on `streaming-no-recycle`. Thank you for
contributing!

## License of contributions

By contributing, you agree that your contributions are licensed under the
project's [Apache License 2.0](LICENSE).
