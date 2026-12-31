---
type: fact
description: "Partly out of date, open the note: The written rules on `println!`, newtype IDs, `unwrap` and the \"inviolable\" direction do not match the code (read 2026-12-24); of the Rust rules in `CODING_STANDARDS.md` CI then enforced only one, in part, and now also blocks on `// SAFETY:` comments, `anyhow` and print macros in `relativist-core` (three files exempt)."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L268-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:54Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:54Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The `CLAUDE.md` lines it cites no longer exist, the rules now live in CODING_STANDARDS.md (which marks newtype IDs as an open decision) and AGENTS.md, and the semgrep rules run through `./check.sh` (CODING_STANDARDS.md, AGENTS.md, check.sh).

- **`println!`:** `CLAUDE.md:63` allows none; `CODING_STANDARDS.md:30-32` allows it only in `relativist-cli`. The code prints from `relativist-core`, because the subcommands live there (`commands.rs`).
- **Newtype IDs:** `CLAUDE.md:67` and `CODING_STANDARDS.md:36` give `struct AgentId(u32)` as the example. The code has `pub type AgentId = u32`, as does SPEC-02 (line 156) and, for `WorkerId`, SPEC-04 (line 156). SPEC-21 (line 362) says both are newtypes.
- **`unwrap`:** `CLAUDE.md:61` bans `unwrap()`; `CODING_STANDARDS.md:27` also bans `expect()` and `panic!`. The code has 23 `unwrap()`, about 22 `expect()` and about 16 `panic!`.
- **"Inviolable" direction:** `CLAUDE.md:54` and `CODING_STANDARDS.md:47-54` call it inviolable; three lines break it.
- **CI coverage:** `CLAUDE.md:103` calls `CODING_STANDARDS.md` "the code rules CI enforces". On 2026-12-24, of its Rust rules, CI enforced one, in part: no `unsafe` in the core. As of 2026-12-26 the semgrep rules in `.semgrep/` block on more:
  - `.semgrep/crates.yml`: `unsafe` needs a `// SAFETY:` comment; no `anyhow` or `eyre`; no print macros in `relativist-core/src/`, except in `commands.rs`, `io/mod.rs` and `bench/validate.rs` (and a test's `SKIP` message); no `dbg!`.
  - `.semgrep/core.yml`, for the architecture rules: core purity, and the dependency direction of `reduction/` and `protocol/`. The direction of `net/`, `partition/` and `merge/` is not there yet.
  - No semgrep rule covers `unwrap()`/`expect()`/`panic!` or newtype IDs.
