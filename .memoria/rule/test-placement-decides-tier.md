---
type: rule
description: "Core engine, distribution and invariant tests are library unit tests (gated); codecs, benchmarks and e2e go in `tests/` (optional); machine-dependent ones are `#[ignore]`d with a one-line reason."
sources: [{ resource: "90037db:CODING_STANDARDS.md#L57-L85" }, { resource: "90037db:CONTRIBUTING.md#L53-L114" }, { resource: "90037db:docs/TESTING.md#L12-L93" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Something every change must keep true (core engine, distribution, invariant): a unit test co-located in the `src/` module (`#[cfg(test)] mod tests`), so it runs in the gate.
- A new example codec, benchmark, CLI or e2e smoke: an integration test under `tests/`.
- Depends on machine speed, RAM or external tools: `#[ignore]` with a one-line reason.

CI enforces only the core that must never break, because new encoders, partition strategies and transports will keep arriving.
