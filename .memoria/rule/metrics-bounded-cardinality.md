---
type: rule
description: "Prometheus labels must stay bounded: never label by round or partition_index; by design only the coordinator is scraped, but no running process serves metrics yet."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L160-L215" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:15:22Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:55Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Allowed label sizes: `worker_id` (<=8), `rule` (6), message `type` (~10). **Never** `round` or `partition_index` (unbounded). Of these, only `rule` is used in the code today.
- Design (SPEC-11): the coordinator owns the `prometheus_client::registry::Registry` and is the single scrape target. Workers run no HTTP server; their measurements ride on `PartitionResult` (`WorkerRoundStats`).
- As of 2026-12-26 that design is not wired: outside tests nothing creates the registry or `CoordinatorMetrics`, or starts the HTTP server, so there is no scrape target even with `--features metrics`. `WorkerRoundStats` does travel on `PartitionResult`, but it is not aggregated into a registry.
- The metrics code exists only with `--features metrics` (`prometheus-client` + `axum`; `observability::{http, metrics}` are cfg-gated). Without it there is no HTTP server.
- OpenMetrics; all names prefixed `relativist_`. `CoordinatorMetrics` defines counters (rounds, partitions dispatched, bytes, interactions by rule), histograms (round/split/merge durations), gauges (active workers, border redexes). The message size histogram (`relativist_message_size_bytes`, label `type`) is specified in SPEC-11 R14 but not in the code.
- IC-tuned histogram buckets (s): `[0.001, 0.005, 0.01, 0.05, 0.1, 0.5, 1.0, 5.0, 30.0]`.
