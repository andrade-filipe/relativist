---
type: fact
description: "`bench-tcp` (streaming) and `bench-tcp-eager` cover the two paths, but no CI workflow runs them, so run both by hand to catch a regression in either; `CHUNK_SIZE` defaults differ per service."
sources: [{ resource: "90037db:docs/operations/docker.md#L99-L155" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:34Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:55Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Both drive `bench` in `tcp_localhost` mode; the harness manages coordinator and workers itself, so no separate containers. Both mount `./data` and `./results` and write `/results/detail.csv` and `/results/summary.csv`.

- Streaming: `mkdir -p results; docker compose --profile bench-tcp run --rm bench-tcp`. Small `--chunk-size` (default `100`) forces multi-batch assembly (SPEC-21 §3.8, SPEC-09 R18a). Override e.g. `CHUNK_SIZE=500 MAX_PENDING_LIFETIME=32 RECYCLE_POLICY=border-clean`.
- Eager (v1-equivalent): `docker compose --profile bench-tcp-eager run --rm bench-tcp-eager`; `--chunk-size` is omitted (`chunk_size = None`).
- CI: QA-D011-004 (2026-04-30) asked for both paths to run in CI, and `docs/operations/docker.md` and a comment in `docker-compose.yml` still say they do. On develop at 2026-12-26 nothing under `.github/workflows` runs Compose or either profile; `extended-tests.yml` only builds the image and runs `--version` in it.

Variables (copy `.env.example` to `.env`, auto-loaded, or pass `-e`):

| Variable | Flag | Compose default | Scope |
|---|---|---|---|
| `NUM_WORKERS` | `--workers`/replicas | `2` | default profile |
| `INPUT_PATH` | `--input` | `/data/input.bin` | default profile |
| `OUTPUT_PATH` | `--output` | `/data/output.bin` | default profile |
| `METRICS_PATH` | `--metrics` | `/data/metrics.json` | default profile |
| `CHUNK_SIZE` | `--chunk-size` | `10000` coordinator, `100` bench-tcp | both |
| `MAX_PENDING_LIFETIME` | `--max-pending-lifetime` | `16` | both (SPEC-21 R37c) |
| `RECYCLE_POLICY` | `--recycle-policy` | `disable-under-delta` | bench (SPEC-22 R10b) |
| `REPRESENTATION` | `--representation` | `dense` | bench |
| `BENCH_SIZES` | `--sizes` | `1000` | bench |
| `BENCH_WORKERS` | `--workers` | `1,2` | bench |
| `BENCH_MODE` | `--mode` | `tcp_localhost` | bench |

`RECYCLE_POLICY`: `disable-under-delta` (safe baseline) or `border-clean` (aggressive, stricter invariants). `REPRESENTATION`: `dense` (v1 baseline) or `sparse` (construction-time micro-bench, single worker only). `BENCH_MODE`: `local` (in-process, fastest) or `tcp_localhost`.
