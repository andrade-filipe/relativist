---
title: Testing tiers
summary: Two-tier test strategy — a fast essential CI gate (library unit tests) and an optional, non-blocking integration suite.
keywords: [testing, ci, gate, cargo test, --lib, integration tests, ignored, essential, optional, extended tests, g1, run_grid, benchmark, horner, codec]
modules: [reduction, merge, partition, net, bench, encoding]
specs: [SPEC-08, SPEC-01, SPEC-09]
audience: [contributor, llm]
status: reference
updated: 2026-06-26
---

# Testing tiers

Relativist will change a lot: contributors will add new encoders/decoders, new
partition strategies, new transports. So CI enforces the **core that must never
break**, and keeps everything else available but **optional**. Three tiers.

## 1. Essential — the required CI gate (`ci.yml`)

Fast (~2-3 min). Blocks merges. Run on every push/PR. `ci.yml` is a thin caller
of the shared `rust-ci.yml` (`andrade-filipe/.github`, pinned by SHA); the
equivalent local commands are:

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo nextest run --workspace --lib           # core engine + G1 (CI uploads the JUnit report)
cargo nextest run --lib --features streaming-no-recycle
cargo nextest run -p relativist-core --lib --features tls security::
cargo test --doc --workspace
cargo test -p xtask                           # the repository tooling
cargo xtask kb check --strict                 # docs/kb: links, frontmatter, and the tests that nodes name
cargo deny --all-features check licenses bans sources
cargo build --release
semgrep scan --config .semgrep --error .      # project rules: pure core, dependency direction, unsafe, anyhow, prints, SPEC-22
```

(`cargo test --lib` is equivalent to the nextest line when nextest is not installed.)
The required check `Check, Lint, Test, Build` is an aggregator job that fails
unless every job of the caller succeeded.

`cargo test --lib` runs the **library unit tests** (~1700). These cover the
reduction engine (the six rules), partition/merge, the SPEC-01 invariants, and —
critically — the **fundamental property G1** (`reduce_all ≅ run_grid`), which is
exercised by ~90 `run_grid` tests in the `merge` module. This is the research
contribution; it is the line CI defends.

It deliberately **does not** run the `tests/` integration binaries.

## 2. Optional — the full integration suite (`extended-tests.yml`)

The `tests/` integration binaries (54 of them): example codecs (Horner, Church),
the benchmark harness, CLI smokes, wire/elastic/streaming end-to-end. Useful, but
**not the core correctness contract** — an example codec or a benchmark is not
something every change must keep green. These are slow: the workflow takes
about 10 minutes.

They run **non-blocking**:

- automatically **weekly** + on manual **workflow_dispatch** (Actions tab), and
- locally any time with plain `cargo test`.

Do **not** mark `extended-tests` as a required status check.

## 3. Environment-fragile — never a gate (`#[ignore]`)

A few tests depend on runner speed, RAM, bash, the release program or Docker.
They are `#[ignore]`d so they never gate anything. The weekly run above also runs
them, for information only. To run them yourself:

```bash
cargo build --release --bin relativist   # without it, some of them skip and still say "ok"
cargo test --no-fail-fast -- --ignored --show-output
```

## Choosing a tier when you add a test

- **Core engine / distribution / invariant** (something every change must keep
  true) → a **library unit test** in the relevant `src/` module, so it runs in the
  gate.
- **A new codec, a benchmark, a CLI/e2e smoke** → an **integration test** under
  `tests/` (optional tier). It runs in `extended-tests` and locally, not in the
  per-PR gate.
- **Depends on machine speed / RAM / external tools** → `#[ignore]` it with a
  one-line reason.

## Local shortcuts

```bash
cargo test --lib        # the gate — fast, run this before pushing (pre-push hook does it)
cargo test              # everything except #[ignore]d
cargo test -- --ignored # the environment-fragile smokes
```
