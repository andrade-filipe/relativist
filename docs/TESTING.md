---
title: Testing tiers
summary: Two-tier test strategy — a fast essential CI gate (library unit tests) and an optional, non-blocking integration suite.
keywords: [testing, ci, gate, cargo test, --lib, integration tests, ignored, essential, optional, extended tests, g1, run_grid, benchmark, horner, codec]
modules: [reduction, merge, partition, net, bench, encoding]
specs: [SPEC-08, SPEC-01, SPEC-09]
audience: [contributor, llm]
status: reference
updated: 2026-12-30
---

# Testing tiers

Relativist will change a lot: contributors will add new encoders/decoders, new
partition strategies, new transports. So CI enforces the **core that must never
break**, and keeps everything else available but **optional**. Three tiers.

## 1. Essential — the required check (`./check.sh`)

About 5 minutes in CI with nothing cached. Blocks merges. The same command runs on
your machine, on every PR (`line / check`) and again after a merge (`after.yml`).
Each step can run alone, as in `./check.sh clippy`:

| Step | What it runs |
|---|---|
| `agents` | `AGENTS.md` has at most 60 lines |
| `fmt`, `clippy` | formatting; clippy on all targets and features, with warnings as errors |
| `semgrep` | project rules: pure core, dependency direction, unsafe, anyhow, prints, SPEC-22 |
| `deny` | dependency policy: licenses, bans and sources |
| `test` | library tests of the workspace: core engine + G1 |
| `test-streaming`, `test-tls`, `test-metrics` | library tests with `streaming-no-recycle`; the `security::` ones with `tls`; the ones of the HTTP endpoints with `metrics` |
| `doctest`, `xtask` | the doctests; the tests of the repository tooling |
| `kb` | `docs/kb`: links, frontmatter, and the tests that nodes name |
| `build` | the release build |

The **library unit tests** (~1700) cover the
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
- locally one file at a time, `cargo test --test <name>`. Do not run plain `cargo test` on a
  developer machine: the whole suite is slow and heavy, and `./check.sh full` runs it only in CI.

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
./check.sh                       # what CI requires
./check.sh fmt clippy            # only these steps
cargo test --test <name>         # one file of the optional tier
cargo test -- --ignored          # the environment-fragile smokes
```
