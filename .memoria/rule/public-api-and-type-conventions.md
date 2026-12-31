---
type: rule
description: "Partly out of date, open the note: `pub(crate)` by default, derives, newtype IDs and IC comments are unenforced; the derive rule needs rewording and the code contradicts the newtype rule."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L57-L73" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:38:54Z" }
---
**Since the switch to `AGENTS.md`:** The rules cited as CLAUDE.md L65-68 are now in CODING_STANDARDS.md:29-37, which marks newtype IDs as an open decision and asks for the derives only "where it makes sense"; the reviewer is now the required check `line / review`, while CodeRabbit is on trial and only comments (docs/MAINTAINER-GITHUB-SETUP.md §4.3, docs/current-phase.md:35, .coderabbit.yaml).

[ran] means the command was run for the source page; [not run] proofs were skipped because cargo and semgrep were out of bounds while a benchmark was running.

- **`pub(crate)` unless truly public** (CLAUDE.md L65): nothing. `cargo-semver-checks` or `cargo-public-api` after the crates.io decision (C7), as an informative check; its proof is not defined yet. rustc's `unreachable_pub` would say little, since every module is `pub mod` (`lib.rs:8-50`). Until then the reviewer checks.
- **Six derives on public types** (L66): 31 of 182 public types have all six, and many must not (sockets, tokens), so a strict check would be wrong. Reword the rule first, then only rustc's `missing_debug_implementations` (informative). Proof (a `pub struct` with no `Debug` → warning) [not run].
- **IDs are newtypes** (L67): the code does the opposite (5 type aliases). Decide first. If kept, semgrep `\btype\s+\w*Id\s*=\s*(u8|u16|u32|u64|usize)\b`, required (finds the 5 [ran]). Real newtypes touch the whole engine and serialized types; dropping the rule costs one line.
- **Comment the IC concepts** (L68): not machine-checkable. The reviewer checks; CodeRabbit can only hint.

Check: none exists; the newtype regex waits for a decision and `missing_debug_implementations` for the rewording; the reviewer covers the rest.
