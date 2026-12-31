---
type: rule
description: "Partly out of date, open the note: Production Rust has no unwrap/expect/panic, println or anyhow; typed thiserror errors, pub(crate) by default, newtype IDs, commented IC concepts."
sources: [{ resource: "90037db:CLAUDE.md#L59-L112" }, { resource: "90037db:CODING_STANDARDS.md#L1-L56" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** Newtype IDs are an open decision: the code uses aliases such as type AgentId = u32, not to be converted without an issue (CODING_STANDARDS.md).

Applies to all code in `relativist-core/` and `relativist-cli/`, by humans and AI agents alike. Full text: `CODING_STANDARDS.md`. Goal: a codebase a newcomer can read and trust.

- No `unwrap()` / `expect()` / `panic!` in production code; use `?` and typed errors. Tests may `unwrap()`.
- No `unsafe` without a `// SAFETY:` comment justifying soundness.
- No `println!` / `eprintln!` in library or production paths; use `tracing` macros. Only exception: CLI user-facing output, kept in the `relativist-cli` presentation layer.
- Library crates use `thiserror` enums, not `anyhow`: one error type per module boundary, converted with `#[from]`.
- `pub(crate)` unless truly public API.
- IDs are newtypes (`struct AgentId(u32)`), never bare integers, so the type system catches mix-ups.
- Public data types derive `#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]` where it makes sense.
- Comment the Interaction Combinator concepts (principal vs. auxiliary ports, active pairs, the six rules, confluence): they are counter-intuitive. Where code encodes a rule or invariant, say which one.
