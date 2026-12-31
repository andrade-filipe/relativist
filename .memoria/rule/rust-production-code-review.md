---
type: rule
description: "In production Rust, no unwrap/expect on fallible input, no println! as log, no unsafe without // SAFETY:, no silently swallowed errors, and every fix or behaviour needs a test that fails without it."
sources: [{ resource: "90037db:.coderabbit.yaml#L1-L114" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

For `**/*.rs`. Formatting and lint style are left to rustfmt and clippy (`-D warnings`) in CI.

In production code, flag:
- `unwrap()`/`expect()` on input that can fail;
- `println!` used as a log (use `tracing`; CLI command output is fine, also in `relativist-core/src/commands.rs`);
- `unsafe` without a `// SAFETY:` comment;
- errors swallowed without a log.

A bug fix or new behaviour needs a test that fails without the change. Say so if it is missing.
