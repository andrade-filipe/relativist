---
type: guide
description: "Install and local failures are mostly environmental; `compute exp` decode failure is expected, and `Normal Form: no` after `reduce` on a terminating net is suspect."
sources: [{ resource: "90037db:docs/reference/troubleshooting.md#L12-L110" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Manual: `docs/reference/troubleshooting.md`. Campaign limits: `docs/benchmarks/limitations.md` (L1–L7) and `docs/benchmarks/campaigns/`.

- Windows SmartScreen ("Windows protected your PC" / "unrecognized app"): binary is unsigned (no EV cert). "More info" → "Run anyway", or `cargo build --release` locally. Open UX issue (ROADMAP 2.37–2.39, Tauri GUI + distribution).
- rustc missing or old: `rustup update stable`; `rustc --version` must satisfy the MSRV in `Cargo.toml`.
- Windows `link.exe not found`: install Visual Studio Build Tools ("Desktop development with C++") or MSYS2 with `mingw-w64`.
- Command not found: add `target/release/` to `PATH` or run `./target/release/relativist`.
- `inspect` says `Normal Form: no` after `reduce` (should not happen on terminating nets): check `--max-steps` too low; non-terminating cycles (out of TCC scope, premise P6); stale `redex_queue` items after an agent delete (bug, file an issue).
- `compute exp` wrong or decode failed: expected. Reduction is correct but the decoder does not walk a cyclic DUP (L5). Confirm structure with `inspect`.
