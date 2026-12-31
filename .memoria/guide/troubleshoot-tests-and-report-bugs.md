---
type: guide
description: "After a branch switch run `cargo clean`; isolate a flaky test with `--test-threads=1`; G1 bug reports need the input `.bin` or its `generate` command."
sources: [{ resource: "90037db:docs/reference/troubleshooting.md#L111-L177" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **`cargo test` fails after a branch switch:** `cargo clean && cargo test`. If still failing, confirm `Cargo.lock` is committed; for hotfixes it may need regenerating (`rm Cargo.lock && cargo build`).
- **Flaky test:** `RUST_BACKTRACE=full cargo test -- --nocapture --test-threads=1 <TEST_NAME>`. File an issue if it reproduces deterministically single-threaded.
- **Bug report** (https://github.com/andrade-filipe/relativist/issues): attach `relativist --version`, `rustc --version`, OS and version, the full command, output and the relevant `raw/` log. For a correctness (G1) bug, include the input `.bin` or the `generate` command that produced it.
