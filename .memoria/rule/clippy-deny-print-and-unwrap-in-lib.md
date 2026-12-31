---
type: rule
description: "Ban printing and `unwrap` in production with two `cfg_attr(not(test), deny(...))` attributes atop `relativist-core/src/lib.rs`, excepting sites via `#[expect(..., reason)]`."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L144-L241" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:05Z" }
---
- proven-by: [check](../fonte/conferencia.md)

```rust
#![cfg_attr(not(test), deny(clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro))] // L1
#![cfg_attr(not(test), deny(clippy::unwrap_used))]                                           // L2, later expect_used
```

- `not(test)` leaves unit tests alone; an attribute in `lib.rs` does not reach `tests/` or `benches/`.
- A justified exception is `#[expect(clippy::unwrap_used, reason = "…")]` at the site.
- The lint names exist in the clippy of the pinned toolchain (checked in the binary), but the draft (2026-12-25) was not run under clippy.

Check: clippy lints L1 and L2 in `relativist-core/src/lib.rs` (still to be written).
