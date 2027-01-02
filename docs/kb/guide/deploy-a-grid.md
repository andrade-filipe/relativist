---
id: guide/deploy-a-grid
type: guide
title: "Run a grid: one process, containers or several machines"
aliases: [SPEC-07/R37, SPEC-07/R38, SPEC-07/R39, SPEC-07/R40, SPEC-07/R41, SPEC-07/R42]
modules: [Dockerfile, docker-compose.yml]
verified_by: []
depends_on: [contract/cli, contract/run-lifecycle, concept/security-tiers]
status: current
---

Goal: run the same net on the cheapest setup that answers your question. Deployment must not change the result, only the cost.
The setups go from shared to distributed memory, so comparing neighbours isolates one cost: `local` (no serialization, no network),
Docker on one host (adds serialization and TCP, no real latency), several machines (adds real latency, bandwidth, unequal hardware).

1. **One process:** `relativist local --workers 4 --input net.bin`. For tests, CI and the G1 baseline.
2. **Docker, one host** (the port is published on this machine only): put `input.bin` in `./data`, then `NUM_WORKERS=4 docker
   compose up --build coordinator worker`. `NUM_WORKERS` sets both the replica count and the coordinator's `--workers` (default 2);
   if you pass `--scale`, keep the two equal. The `bench-tcp` (streaming, chunk 100) and `bench-tcp-eager` profiles smoke-run both
   construction paths; despite the names they run `bench`, which is in-process ([[contract/bench-cli-and-csv]]).
3. **Several machines:** build, copy the binary to each, start the coordinator with `--bind 0.0.0.0:9000` and a `--token`, then each
   worker with `--coordinator <ip>:9000` and the same token (`--token` or `RELATIVIST_TOKEN`): without it the coordinator refuses the
   worker and keeps waiting. Open the port only to the workers. The `scripts/deploy.sh` of the design was never written.

The image builds and runs on the same Debian release on purpose: a newer builder has a newer glibc and the binary does not start.
The build compiles a stub first to cache dependencies, then checks that `--version` answers, so a stub can not ship. Release tags
publish the image to GHCR. Docker is a convenience for reproduction, not a requirement.

gap: the weekly CI runs the README's Docker example (4 workers; it checks exit codes and a non-empty output), but does not
compare its result with a local run. Only the ignored Horner test does, by the decoded value, not by the net.
