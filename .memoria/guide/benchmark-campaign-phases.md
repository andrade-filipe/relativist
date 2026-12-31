---
type: guide
description: "Run Sequential+Local, then TcpLocalhost on Docker, then physical LAN; `relativist bench` covers only the first, TCP campaigns need external orchestration."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L147-L204" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

They decompose overhead layer by layer. Status and estimates are as of plan v1.1 (2026-04-09).

1. **Sequential + Local:** `reduce_all` baseline and in-process grid; algorithmic overhead only. COMPLETE then: 1900 datapoints, validated with `relativist validate`.
2. **TcpLocalhost via Docker:** coordinator and workers in separate containers on one machine over loopback (`docker compose`); adds serialization and TCP overhead (~0.01 ms RTT). Estimated ~400–600 more datapoints on a selected subset.
3. **TcpNetwork on physical machines:** real LAN (~0.1–1 ms RTT). MUST per SPEC-09 R27, conditional on hardware; if infeasible, report TcpLocalhost and document the limitation (plan Section 10.2 fallback). Estimated ~120 more datapoints.

`relativist bench` supports only Sequential and Local (in-process). For TCP modes use `docker compose` or manage the `coordinator` and `worker` subcommand processes manually; both are fully functional for this.
