---
type: fact
description: "Scale with `NUM_WORKERS`, not `--scale`; the compose coordinator does not reduce a partition itself, because hybrid mode (D-006, SPEC-20) needs `--hybrid`, and only then does it need a worker's CPU budget."
sources: [{ resource: "90037db:docs/operations/docker.md#L12-L98" }]
generated: { by: author/claude-opus-5-6, at: "2027-01-02T17:45:00Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- `docker compose up coordinator worker` (no `--profile`) is the v1-style topology: coordinator plus N workers over TCP sharing `./data:/data`. Default `NUM_WORKERS=2`; override as `NUM_WORKERS=4 docker compose up coordinator worker`.
- `NUM_WORKERS` sets both `coordinator --workers` and worker `deploy.replicas`, so the coordinator waits for the right count. Never use `--scale`.
- Coordinator binds `0.0.0.0:9000` (published on `127.0.0.1:9000` only, so another machine needs a token and a changed address: `docs/operations/docker.md`); workers use `coordinator:9000` and declare `depends_on: coordinator`.
- Input `./data/input.bin`, outputs `./data/output.bin`, `./data/metrics.json`; paths are parametrised (D-017 / TASK-0730) so multi-run demos do not collide.
- Without Compose: `docker run --rm -v "$(pwd)/data:/data" relativist:latest coordinator --workers 2 --bind 0.0.0.0:9000 --input /data/input.bin --output /data/output.bin`
- **Hybrid coordinator (post-D-006, SPEC-20) is opt-in:** with `--hybrid`, the coordinator takes one partition and reduces it alongside remote workers, to use spare CPU on its node; then **give its container the same CPU budget as a worker**. The default is off (`hybrid_coordinator: false`), and neither the `coordinator` command in `docker-compose.yml` nor the `docker run` line above passes the flag, so there the coordinator does not reduce a partition of its own. `docs/operations/docker.md` presents hybrid as a v2 breaking change that is always active; the code does not do that. It also gives `local_interaction_count > 0` per round in the logs as the sign that the path is active, but no code emits that field. Healthcheck/ready semantics unchanged: ready before any worker connects.
