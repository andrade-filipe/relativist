---
type: rule
description: "TDD is mandatory, and fmt, clippy with -D warnings and cargo test --lib must pass before every push; the full cargo test is an optional tier."
sources: [{ resource: "90037db:CLAUDE.md#L1-L58" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Write tests first. Run before every push (this is what CI requires):

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --lib
```

- `cargo test --lib` is the required gate: about 1700 library unit tests, including about 90 `run_grid`/G1 tests (count as of 2026-06-26).
- Full `cargo test` adds the integration tier (example codecs, bench, e2e). It is slow (Horner about 256 s) and optional: `extended-tests.yml` or local. Release build: `cargo build --release`.
- The toolchain is pinned to 1.96.0 (`rust-toolchain.toml`) so local clippy/fmt match CI exactly.
- Enable the local gate once with `git config core.hooksPath .githooks`; pre-push then runs fmt, clippy and `--lib`.
- Tiers are documented in `docs/TESTING.md`.
