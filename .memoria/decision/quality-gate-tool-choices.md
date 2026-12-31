---
type: decision
description: "Planned quality gates: rustfmt, strict clippy, nextest and proptest are required, semgrep is required after triage; mutation, coverage and unused-dependency checks start informative."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L563-L599" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Tool | Use | License | Gate, wave | Status |
|---|---|---|---|---|
| rustfmt, clippy (`-D warnings` + `unwrap_used`, `expect_used`, `print_stdout`, `undocumented_unsafe_blocks`) | standards as law | MIT/Apache-2.0 | required, W0/W1 | keep + extend |
| cargo-nextest ≥ 0.9.150 | test runner, JUnit report; doctests stay on `cargo test --doc` | MIT/Apache-2.0 | required, W1 | adopt |
| cargo-mutants | mutation: on diff (informative), full core weekly | MIT | CI, W2 | adopt |
| cargo-llvm-cov | coverage delta → ratchet | MIT/Apache-2.0 | CI, informative first, W2 | adopt |
| semgrep CE (or Opengrep) + project rules | SAST; replaces SPEC-22's ad-hoc grep lints | LGPL-2.1 | required after triage, W1 | adopt |
| cargo-machete | unused dependencies | MIT/Apache-2.0 | informative, W1 | adopt |
| cargo-semver-checks | public API breaks | MIT/Apache-2.0 | required if published | deferred (after C7) |
| proptest | invariant property tests | MIT/Apache-2.0 | required (in tests) | keep |
