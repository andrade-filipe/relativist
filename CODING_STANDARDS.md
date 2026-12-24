# Coding Standards — Relativist

These are the rules for any code that lands in `relativist-core/` or `relativist-cli/`. They
apply to humans and to AI agents equally. They are intentionally short; the goal is a codebase a
newcomer can read and trust.

> **Workflow:** Relativist now uses **RPI (Research → Plan → Implement)**, not the older
> Spec-Driven Development pipeline. See [`.claude/agents/README.md`](.claude/agents/README.md) and
> [`CONTRIBUTING.md`](CONTRIBUTING.md). These standards are the "how the code must look" half;
> RPI is the "how the work flows" half.

## Non-negotiables (CI enforces these)

These three must pass before every push, with **zero regressions** in the test count:

```bash
cargo fmt --all --check                                    # formatted
cargo clippy --all-targets --all-features -- -D warnings   # no warnings
cargo test --lib                                           # library tests green
```

CI runs more: doctests, the `streaming-no-recycle` feature, semgrep, cargo-deny and the release build. The full list is in
[`docs/TESTING.md`](docs/TESTING.md). Of the Rust rules below, CI checks only one, in part: no `unsafe` in the core.

The v1 frozen test floor (690, on `v1-feature-complete`) must never drop. Adding code means
adding tests; the test count goes up, never silently down.

## Rust rules

- **No `unwrap()` / `expect()` / `panic!` in production code.** Use `?` and typed errors. Tests
  may `unwrap()` freely.
- **No `unsafe` without a `// SAFETY:` comment** that justifies why it is sound.
- **No `println!` / `eprintln!` in library/production paths.** Use `tracing` macros
  (`tracing::info!`, `debug!`, …). CLI user-facing output is the only exception. It belongs in
  the `relativist-cli` presentation layer; today `relativist-core/src/commands.rs` prints too.
- **Errors:** `thiserror`-derived enums, not `anyhow`, in library crates. One error type per
  module boundary; convert at boundaries with `#[from]`.
- **Visibility:** prefer `pub(crate)`; make something `pub` only when it is genuinely public API.
- **IDs are newtypes:** `struct AgentId(u32)`, never bare integers, so the type system catches
  mix-ups. (Open decision: the code uses aliases today, `type AgentId = u32`. Do not convert them, and do
  not stop on this, without an issue.)
- **Derives on public data types:** `#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]`
  where it makes sense.
- **Comment the IC concepts.** Interaction Combinator semantics (principal vs. auxiliary ports,
  active pairs, the six rules, confluence) are counter-intuitive to most programmers. Where code
  encodes a rule or invariant, say which one in a comment.

## Architecture rules

The core layer is **pure**: `net/`, `reduction/`, `partition/`, `merge/` contain **no async, no
tokio, no I/O**. Networking and orchestration live above them. The dependency direction is
one-way and inviolable:

```
net  <-  reduction  <-  partition  <-  merge  <-  protocol  <-  coordinator/worker
```

A lower layer must never import a higher one. If you find yourself wanting `net` to know about
TCP, the design is wrong — push the dependency upward instead.

## Tests

- **TDD is required** — write the failing test first, then the code to pass it, then refactor
  (red → green → refactor). Behavior arrives with a test that would have failed without it. Use
  the `beck-tdd-pattern-family` skill for the strategy. Tiers + where each test goes:
  [`docs/TESTING.md`](docs/TESTING.md).
- Core engine / distribution / invariant behavior → a **library unit test** (runs in the
  `cargo test --lib` gate). Example codecs / benchmarks / e2e → an integration test in `tests/`.
- Co-locate unit tests with the code (`#[cfg(test)] mod tests`); integration tests in `tests/`.
- Property-based tests (proptest) guard the algebraic invariants (confluence, structural
  equality modulo renaming). Regressions are checked in under `proptest-regressions/`.
- The fundamental property `reduce_all(net) ≅ run_grid(net, n)` (graph isomorphism) is the
  contract every distribution change must preserve. If a change can affect it, add/extend a test
  that asserts it.

## Commits

- Conventional Commits: `feat`, `fix`, `docs`, `refactor`, `test`, `perf`, `ci`, `chore`, `build`, `revert`.
- One logical change per commit; keep the three checks green at each commit.
- Specs and code are always written in **English**.

## Specs as reference (not gospel)

The 28 formal specs in [`docs/specs/`](docs/specs/) document the design and the invariants (SPEC-01:
T1–T7, D1–D6, I1–I7, G1). Under RPI they are **reference**, not a process gate: read them to
understand *why* the system is shaped the way it is, cite them when a change touches an invariant,
but you no longer have to author a new spec before every change. New theory still flows
Theory → design note → code.
