---
type: fact
description: "Binding 0.0.0.0 without a token only logs warnings and the coordinator proceeds; the spec's --insecure flag is not wired."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L81-L159" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Default bind `127.0.0.1:9000` avoids accidental exposure; anything else needs `--bind`/`-b` (`tailscale[:PORT]` shorthand supported).
- `security::check_bind_warnings` on `0.0.0.0` always warns "Binding to all interfaces (0.0.0.0). Ensure authentication is enabled for non-trusted networks."; without a token it also warns "No authentication configured while binding to all interfaces. Use --token for production deployments."
- It warns, never refuses.
- `--insecure` (suppress bind warnings) is in the spec but **not yet wired** in `config.rs`.
- Coordinator flags (`CoordinatorArgs`): `--bind`, `--token` (`auto` or base64), `--token-file`, `--tls-cert`, `--tls-key`. Worker (`WorkerArgs`): `--coordinator`/`-c HOST:PORT` (required), `--token` or `RELATIVIST_TOKEN`, `--tls-ca`.
- Registration: worker sends `Register{ protocol_version, auth_token }`; the coordinator validates in constant time and replies `RegisterAck` (with `WorkerId`) or `RegisterNack{ reason: "authentication failed" }` and closes. The error is deliberately generic to leak no internal state.
