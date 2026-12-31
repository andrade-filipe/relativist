---
type: guide
description: "`--abort-on-container-exit` SIGKILLs the coordinator before metrics flush; use `docker compose up -d` plus `docker wait`."
sources: [{ resource: "90037db:docs/reference/troubleshooting.md#L12-L110" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:15:46Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:45Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Input not found: `ls data/input.bin`; check the volume is mounted.
- Windows Git Bash rewrites `/data` to `C:\Program Files\Git\data` and the mount fails: `MSYS_NO_PATHCONV=1 docker compose up`, or use PowerShell.
- `metrics.json` missing after `docker compose up --abort-on-container-exit --exit-code-from coordinator`: the flag SIGKILLs the coordinator when the first worker exits. Use `docker compose up -d` + `docker wait relativist-coordinator-1` (as in `reproduce_article/scripts/bench_docker_resume2.sh`; L7).
- Docker Desktop out of space (`no space left on device`): restart it; `docker system df`, `docker builder prune -af` (build cache), `docker image prune -af` (unused images).
- Worker `authentication failed` / `version mismatch`: `--token` mismatch between coordinator and worker (the worker also reads `RELATIVIST_TOKEN`; the manual's `--auth-token` does not exist); or different binary versions (compare `relativist --version`). The manual also lists `--features zero-copy` on only one side (`docs/guides/v2-features.md` requires it on both peers to read rkyv archives), but this cannot be the cause today: only tests call `send_frame_v2`, the one function that sends archived frames.
- Worker cannot reach coordinator: `nc -vz <COORD_HOST> 9000` should say open; on timeout open TCP 9000 (or your port) on the coordinator host (Windows Defender Firewall, iptables).
