---
type: fact
description: "Never drive Docker benchmark runs with `--abort-on-container-exit` (the coordinator is killed before writing results; use `up -d` + `docker wait`); Windows hosts may also report 0 peak memory."
sources: [{ resource: "90037db:docs/operations/docker.md#L156-L188" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:25Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **Coordinator shutdown race (L7):** do **not** drive benchmark runs with `docker compose up --abort-on-container-exit --exit-code-from coordinator`. When the first worker exits, Compose sends SIGTERM (then SIGKILL, exit `137`) to the coordinator before it persists `metrics.json` and `output.bin`: the reduction completes but the artefacts never land. Start detached and let the coordinator exit on its own:
```bash
docker compose up -d coordinator worker
docker wait relativist-coordinator-1     # blocks until the coordinator finishes
```
  `reproduce_article/scripts/bench_docker_resume2.sh` uses this. An internal SIGTERM handler is tracked as optional hardening in `docs/roadmap.md`. See `docs/benchmarks/limitations.md` (L7).
- **Worker "connection refused":** workers dial `coordinator:9000` through Compose DNS; if you change the coordinator `--bind`, update each worker's `--coordinator`.
- **Coordinator exits at once with no output:** `INPUT_PATH` must exist inside the container (host default `./data/input.bin`) and `--input` must be a valid bincode-serialised `Net`.
- **Port 9000 in use (Windows / WSL 2):** remap the published port and keep the in-container bind: `docker run -p 19000:9000 ... --bind 0.0.0.0:9000`.
- **`peak_memory_during_construction` = 0:** `/proc/self/VmHWM` (SPEC-09 R18a) may be unreadable in the container under Docker Desktop on Windows; Linux hosts report it correctly.
