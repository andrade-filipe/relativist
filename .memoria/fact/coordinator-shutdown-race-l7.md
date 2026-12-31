---
type: fact
description: "L7: `compose up --abort-on-container-exit` can kill the coordinator (exit 137) before it saves `metrics.json` and `output.bin`; use `up -d` plus `docker wait`."
sources: [{ resource: "90037db:docs/benchmarks/limitations.md#L60-L99" }, { resource: "90037db:docs/benchmarks/phase-2-docker.md#L12-L103" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:15Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`docker compose up --abort-on-container-exit --exit-code-from coordinator` sends the coordinator SIGTERM, then SIGKILL (exit 137), as soon as the first worker exits. The reduction completes but the artifacts are lost.

Mitigation: `run_docker_cycle()` in `reproduce_article/scripts/bench_docker_resume2.sh` runs `docker compose up -d` and `docker wait relativist-coordinator-1` until the coordinator exits by itself, with no abort flag. Do the same in stress campaigns or when the coordinator is slow to flush metrics (see also [v1-stress.md](../../docs/_archive/benchmarks-historical/v1-stress.md)).

An internal SIGTERM handler in the coordinator is optional hardening, recorded in ROADMAP 2.x.
