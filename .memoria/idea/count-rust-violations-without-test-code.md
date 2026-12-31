---
type: idea
description: "Count unwraps, panics and prints by stripping comments, strings and test-only items before matching; plain grep gave 884 `.unwrap()` where production has 23."
serve_quando: ["I need to count unwraps, panics or prints in production Rust code and grep is inflated by tests."]
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L120-L143" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:05Z" }
---
- proven-by: [check](../fonte/conferencia.md)

A throwaway Python script:
1. Read every `.rs` file under the `src/` folders.
2. Blanked comments and string contents.
3. Removed every item under `#[cfg(test)]`, `#[cfg(all(test, …))]`, `#[test]` and `#[tokio::test]`, plus the 5 files that exist only as test modules.
4. Matched regular expressions.

A plain `grep` for `.unwrap()` gives 884, not 23.

Limits: this is text matching, not type checking, so Clippy can give slightly different numbers. Code behind `#[cfg(debug_assertions)]` and `#[cfg(windows)]` counts as production. Module direction was matched on `crate::<module>` paths; `super::super` paths in the core were checked by hand and are only in tests.
