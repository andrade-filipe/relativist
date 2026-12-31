---
type: rule
description: "Partly out of date, open the note: No `unwrap()`, unjustified `unsafe`, `println!` or `anyhow` in production; semgrep blocks the last three (clippy on Linux would miss the Windows-only `unsafe` blocks), and nothing blocks `unwrap()` yet."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L57-L73" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:54Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:54Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** There is no CI job `gate`: semgrep is a step of `./check.sh`, which the `line / check` check runs on every PR, and the Rust rules the note cites by CLAUDE.md line are now in CODING_STANDARDS.md (check.sh:14, check.sh:37-39, docs/TESTING.md, CLAUDE.md only imports AGENTS.md).

State on 2026-12-26; the counts and proofs are from 2026-12-24.

[ran] means the command was run for the source page; [not run] proofs were skipped because cargo and semgrep were out of bounds while a benchmark was running.

- **No `unwrap()`** (CLAUDE.md L61): nothing checks it. L2: `clippy::unwrap_used`, later `expect_used`, required after clean-up. 23 sites to fix or justify, 5 in the reduction hot path: measure before changing those. Proof (`Some(1).unwrap();` in non-test code → clippy error) [not run].
- **`unsafe` needs `// SAFETY:`** (L62): `.semgrep/spec22.yml:18-28` bans `unsafe` in the four core folders only. For the rest of `relativist-core/src/` and `relativist-cli/src/`, `unsafe-needs-safety-comment` in `.semgrep/crates.yml` (planned as S4, added by #99) blocks. On 2026-12-24 there was one violation, `bench/memory_probe.rs:212`; now all 3 blocks in that file have a `// SAFETY:` comment. The plan also named `clippy::undocumented_unsafe_blocks`, which is not turned on. **Clippy alone would pass by mistake**: all 3 production blocks are Windows-only and CI lints on Linux. A Python emulation of S4, on the file as it was on 2026-12-24, flagged line 212 only and passed 195 and 218 [ran].
- **No `println!`, use `tracing`** (L63): `no-print-in-the-library` in `.semgrep/crates.yml` (#99) blocks print macros in `relativist-core/src/`, and `no-dbg` blocks `dbg!` in both crates. They do the job planned as L1 (`clippy::print_stdout`, `print_stderr`, `dbg_macro`), which was not turned on. 115 sites in 3 files, all CLI or report output: the rule excludes those files (`commands.rs`, `io/mod.rs`, `bench/validate.rs`), and that list may only shrink, because the standard wants them in `relativist-cli`. The proof planned for L1 (`println!("x");` in `net/core.rs` → `print_stdout` error) was [not run].
- **`thiserror`, not `anyhow`** (L64): not violated. `no-anyhow` in `.semgrep/crates.yml` (planned as S5, added by #99) blocks it in every `Cargo.toml`. Proof (`anyhow = "1"` in `relativist-core/Cargo.toml` → 1 finding) [not run; 0 on 2026-12-24: ran]. A `cargo-deny` ban fits worse: `anyhow` is already in `Cargo.lock` through 6 third-party crates, each needing an exception.

Check: semgrep in the CI job `gate`, with `.semgrep/spec22.yml` and `.semgrep/crates.yml`. Still to be written: `clippy::unwrap_used` denied for non-test code after clean-up.
