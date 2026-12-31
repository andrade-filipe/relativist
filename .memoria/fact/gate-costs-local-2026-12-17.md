---
type: fact
description: "Measured locally (4 cores, WSL2): clippy 67 s, lib tests 137 s (133 s one test), coverage 189 s, full core mutation about 2 h 07 min."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L412-L455" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:31Z" }
---
- proven-by: [check](../fonte/conferencia.md)

GitHub runners differ; measure on the first CI run.

| Gate | Cost |
|---|---|
| fmt | 1 s |
| clippy `-D warnings` | 67 s cold |
| lib tests (`--lib`) | 137 s test time, 133 s of it one test (Q0); ~4 s without it |
| doctests | not measured |
| deny licenses/bans/sources | < 1 s after metadata |
| semgrep (`p/rust` + project rules) | 7 s |
| CodeRabbit | free on public repos |
| coverage delta (llvm-cov) | 189 s |
| mutation on the diff (`--in-diff`, core) | baseline build 48 s + tests 25 s (with the skip); per-diff cost to measure |
| kb check | not built yet |
| deny advisories, osv-scanner | 3 s |
| full core mutation | ≈ 2 h 07 min for 360 mutants (§3.1 of the spec) |
| extended tests | not measured (C1) |
| machete | < 1 s |
