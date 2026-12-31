---
type: fact
description: "The execution paths add one overhead layer each (sequential, local, Docker TCP, LAN TCP), but the CSV mode label alone does not prove it: `bench --mode=tcp_localhost` runs in-process."
sources: [{ resource: "90037db:docs/benchmarks/README.md#L168-L208" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:10:51Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:09Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Modes and overhead layers, by the command that really runs:

| Command | CSV mode | Overhead added |
|---|---|---|
| `relativist reduce` | `sequential` | none (baseline) |
| `relativist local -w N` | `local` | partition and merge in-process |
| `docker compose up` | `tcp_localhost` | plus serialization and TCP loopback |
| `coordinator`/`worker` on LAN | `tcp_network` | plus real RTT and jitter |

Caveat for `bench` output: `relativist bench --mode=tcp_localhost` (and `tcp_network`) still calls the in-process `run_grid` and only writes the requested label in the row, so it adds no serialization or TCP cost and is equivalent to `local` (`relativist-core/src/bench/suite.rs:485-495`, QA-D012-003). The real TCP path is `reproduce_article/scripts/bench_docker_v2.sh`. Check which tool produced a `tcp_localhost` row before reading it as network overhead.

Caveat for `overhead_ratio`: `bench` computes it as 1 − compute time / wall clock, while the Docker and LAN scripts compute max(0, 1 − efficiency). Subtracting one from the other does not isolate a layer; compare wall clocks, or recompute the ratio with one formula.
