---
type: decision
description: "Harbor (Inspect AI as fallback), mini-swe-agent control arm, DuckDB, Criterion or divan, and gungraun or CodSpeed; src/bench and reproduce_article stay frozen."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L523-L562" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Tool | For | License | Where | Wave | Status |
|---|---|---|---|---|---|
| Harbor (pinned) | harness- and model-agnostic agent evals; adapters for Claude Code, OpenCode, Hermes, Codex, Goose, Aider, mini-swe-agent; custom agents | Apache-2.0 | laptop + Docker | W2 | adopt |
| Inspect AI + inspect_swe | plan B runner | MIT | laptop | — | fallback |
| mini-swe-agent | control arm (detects model/infra drift) | MIT | laptop | W2 | adopt |
| DuckDB | query eval results (ATIF, `result.json`) | MIT | laptop | W2 | adopt |
| Criterion or divan | real product benchmarks (replace the placeholder) | Apache-2.0/MIT | local + CI | W2 | adopt |
| gungraun (ex iai-callgrind) or CodSpeed (simulation) | noise-robust perf regression by instruction counts | MIT/Apache-2.0; CodSpeed free for OSS, unverified | CI, informative | W5 | adopt, pick one in E2 |
| `src/bench/` suite + `reproduce_article/` | research benchmarks and frozen article evidence | Apache-2.0 | local | — | keep (frozen) |
