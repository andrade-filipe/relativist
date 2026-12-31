---
type: fact
description: "Hybrid coordinator shipped; dynamic join is partial and experimental outside `local`; departure is detection-only, with reclaim deferred to v2.1."
sources: [{ resource: "90037db:docs/reference/next-steps.md#L59-L88" }, { resource: "90037db:docs/roadmap.md#L12-L47" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The central v2 insight: strong confluence (Lafont 1997; Property P1 in ARG-001) makes the result independent of who reduces what and in what order, so work can be redistributed at any point. v1 does not exploit this. Roadmap items marked "confluence-enabled" would be incorrect or need complex consensus without it.

- **Coordinator as worker** (DONE, D-006 / SPEC-20 §3.1): the coordinator reduces one partition in parallel, so K machines give K parallelism, not K-1. Shipped via D-006 Phases B-E (audit + refactor); the LLM attempt is archived at tag `v2-llm-experiment-archive`.
- **Dynamic join** (PARTIAL, SPEC-20 §3.2): windowed admission (`--join-window-min/max-ms`, `--retain-partitions`), hybrid in-process + remote worker set. TCP join is exercised by tests, not by locked benchmarks. It lifts, for joining, the v1 fixed worker count (SPEC-06 R24).
- **Departure** (PARTIAL, D-006 §3.3, Option A): `GridConfig.elastic_departure: bool = false` is the default; true emits a one-time warning. Shipped: `release_worker` on detected departure and the `AllWorkersDeparted` error. The reclaim path (R13-R18, rebuild from retained partitions) was removed in D-006 Phase D; mid-session catastrophic departure recovery is deferred to v2.1.
