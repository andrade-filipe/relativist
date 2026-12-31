---
type: guide
description: "The LAN phase (SPEC-09 R27, MUST, hardware permitting) uses 4 and 8 machines, measures latency and bandwidth, and runs the configurations that sped up in Phase 2."
serve_quando: ["I finally have several real machines on a network and want to measure the grid beyond localhost, comparably with the earlier runs."]
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L591-L646" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. Deploy on 4 and 8 machines (SPEC-07, bare metal or Docker).
2. Measure baseline latency (`ping`, `iperf3`) and log it in the environment record.
3. Run the benchmarks with speedup > 1.0 in Phase 2.
4. Append to the same CSVs with `mode=tcp_network`.
5. Record latency and bandwidth per run.
6. Without hardware, report TcpLocalhost only and document it as a limitation.
