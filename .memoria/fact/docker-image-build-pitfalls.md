---
type: fact
description: "The Docker builder is pinned to `rust:slim-bookworm` because untagged `rust:slim` tracks Trixie and breaks the bookworm runtime with a dynamic linker error."
sources: [{ resource: "90037db:docs/operations/docker.md#L12-L98" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:25Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Manual: `docs/operations/docker.md`. Run from the repo root (`Dockerfile`, `docker-compose.yml`, `.env.example`): `docker build -t relativist:latest .`

- Builder `rust:slim-bookworm` runs `cargo build --release -p relativist-cli --locked`; its GLIBC (2.36) must match the runtime base. A dummy-source layer caches dependencies independently of source changes.
- Runtime `debian:bookworm-slim` holds only `/usr/local/bin/relativist` and `ca-certificates`, no toolchain or source. `WORKDIR /data`; the `ENTRYPOINT` is the binary, so compose `command:` starts at the subcommand (`coordinator`, `worker`, `bench`).
- Compose `build: .` builds lazily on first `up`/`run`; after source changes use `docker compose build` or `--build`.
