---
type: fact
description: "Logs go to stderr; with RUST_LOG unset, hot paths are WARN and lifecycle modules INFO, and levels cannot change at runtime."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L160-L215" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:34Z" }
---
- `init_tracing(&ObservabilityConfig{ log_format, role })` writes to stderr to keep stdout clean for CSV/data pipelines.
- `--log-format`: `text` (always the default) or `json` (only when asked for). SPEC-11 R3 plans `json` as the default when not on a TTY, and `docs/reference/cli.md` and the flag's help text say the default is auto-detected from the TTY, but `relativist-cli/src/main.rs` falls back to `text` with no TTY detection; pass `--log-format json` in Docker or log aggregation. Both include target, thread ID, timestamp; file/line off.
- `ProcessRole`: `Coordinator`, `Worker`, `Local` (`relativist local`: logging on, HTTP off).
- Default filter `observability::tracing_init::DEFAULT_LOG_FILTER`: WARN for `reduction`, `protocol` (frame/tcp/unix), `net` and everything else; INFO for `coordinator`, `worker`, `partition`, `commands`, `observability`, `security`, and specifically `protocol::coordinator` and `protocol::worker`. Those two and `commands` emit the real lifecycle events, so they need their own directives (most specific wins).
- Override per target: `RUST_LOG=relativist_core::reduction=trace`.
- FSM transitions and error categories (invariant violations, protocol errors, FSM `Error`, fatal/merge failures) log at INFO/ERROR (SPEC-11 R7/R9a).
- No runtime level changes and no rotation/retention (use external tools).
