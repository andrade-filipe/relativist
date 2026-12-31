---
type: fact
description: "Partly out of date, open the note: The 54 `tests/` binaries run non-blocking (weekly, manual or plain `cargo test`, ~10 min); `extended-tests` must not be a required check."
sources: [{ resource: "90037db:CONTRIBUTING.md#L53-L114" }, { resource: "90037db:docs/TESTING.md#L12-L93" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:10Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** Locally the integration tests run one file at a time with `cargo test --test <name>`, never plain `cargo test`, because `d014_stop_rule_oom` exhausts memory (AGENTS.md, docs/TESTING.md).

**Optional (`extended-tests.yml`)**: 54 integration binaries (Horner and Church codecs, benchmark harness, CLI smokes, wire/elastic/streaming e2e). They are useful but not the core correctness contract, and slow (about 10 minutes). They run weekly, on `workflow_dispatch`, and locally with `cargo test`. Do not mark `extended-tests` as a required status check.

**Environment-fragile (`#[ignore]`)**: a few D-014 stress-curve smokes depend on runner speed, RAM, or python/bash + matplotlib (wall-budget trips, RSS measurement, plotting). They never gate. Run with `cargo test -- --ignored`.
