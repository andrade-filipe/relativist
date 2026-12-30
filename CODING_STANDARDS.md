# Coding Standards — Relativist

These are the rules for any code that lands in `relativist-core/` or `relativist-cli/`. They
apply to humans and to AI agents equally. They are intentionally short; the goal is a codebase a
newcomer can read and trust.

These standards say how the code must look. How the work flows is in
[`CONTRIBUTING.md`](CONTRIBUTING.md).

## Non-negotiable (CI enforces it)

`./check.sh` passes before you open a pull request, with **zero regressions** in the test count.
What it runs is in [`docs/TESTING.md`](docs/TESTING.md). Of the Rust rules below it checks only
some, in part: read them.

The v1 frozen test floor (690, on `v1-feature-complete`) must never drop. Adding code means
adding tests; the test count goes up, never silently down.

## Rust rules

- **No `unwrap()` / `expect()` / `panic!` in production code.** Use `?` and typed errors. Tests
  may `unwrap()` freely.
- **No `unsafe` without a `// SAFETY:` comment** that justifies why it is sound.
- **No `println!` / `eprintln!` in library/production paths.** Use `tracing` macros
  (`tracing::info!`, `debug!`, …). CLI user-facing output is the only exception, and stays in the
  `relativist-cli` presentation layer.
- **Errors:** `thiserror`-derived enums, not `anyhow`, in library crates. One error type per
  module boundary; convert at boundaries with `#[from]`.
- **Visibility:** prefer `pub(crate)`; make something `pub` only when it is genuinely public API.
- **IDs are newtypes:** `struct AgentId(u32)`, never bare integers, so the type system catches
  mix-ups. (Open decision: the code uses aliases today, `type AgentId = u32`. Do not convert them
  without an issue.)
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
  (red → green → refactor). Behavior arrives with a test that would have failed without it. Tiers +
  where each test goes: [`docs/TESTING.md`](docs/TESTING.md).
- Core engine / distribution / invariant behavior → a **library unit test** (runs in
  `./check.sh`). Example codecs / benchmarks / e2e → an integration test in `tests/`.
- Co-locate unit tests with the code (`#[cfg(test)] mod tests`); integration tests in `tests/`.
- Property-based tests (proptest) guard the algebraic invariants (confluence, structural
  equality modulo renaming). Regressions are checked in under `proptest-regressions/`.
- The fundamental property `reduce_all(net) ≅ run_grid(net, n)` (graph isomorphism) is the
  contract every distribution change must preserve. If a change can affect it, add/extend a test
  that asserts it.

## Commits

- Conventional Commits: `feat`, `fix`, `docs`, `refactor`, `test`, `perf`, `ci`, `chore`, `build`, `revert`.
- One logical change per commit.
- Specs and code are always written in **English**.

## Specs as reference (not gospel)

The 28 formal specs in [`docs/specs/`](docs/specs/) document the design and the invariants (SPEC-01:
T1–T7, D1–D6, I1–I7, G1). They are **reference**, not a process gate: read them to
understand *why* the system is shaped the way it is, cite them when a change touches an invariant,
but you no longer have to author a new spec before every change. New theory still flows
Theory → design note → code.
