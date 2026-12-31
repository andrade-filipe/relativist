---
type: fact
description: "No rule or test in the cited sources requires documented `relativist` command lines to parse, and some do not: `coordinator --port` in `CONTRIBUTING.md` and `--auth-token` in `docs/benchmarks/phase-3-lan.md`."
sources: [{ resource: "90037db:CONTRIBUTING.md#L115-L175" }, { resource: "90037db:docs/benchmarks/phase-3-lan.md#L329-L431" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:08:39Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:09Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Neither cited unit states a requirement that documented command lines parse with `Cli::try_parse_from`, or mentions such a test. The unit tests in `relativist-core/src/config.rs` do call `Cli::try_parse_from`, but on argument lists written in the tests, not on lines read from the docs.

What the sources do show:
- `CONTRIBUTING.md` documents `cargo run --release -- local | coordinator | worker` command lines. Its `coordinator` line uses `--port 9000`, which `CoordinatorArgs` does not have; the flag is `-b/--bind`.
- `docs/benchmarks/phase-3-lan.md` documents `relativist-axis1 coordinator | worker | inspect | reduce` command lines for the LAN campaign. Its section 5 `coordinator` and `worker` lines use `--auth-token`, which neither subcommand has; the flag is `--token`.
