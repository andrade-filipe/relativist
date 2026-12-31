---
type: fact
description: "AuthToken is a 32-byte per-session CSPRNG secret, compared in constant time and redacted; the generated token file is 0600 only on Unix."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L12-L80" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:25Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- `security::token::AuthToken`: 256-bit (32 bytes). `--token auto` uses `rand::rngs::OsRng`.
- Base64 standard alphabet, 44 characters (`to_base64`/`from_base64`); sent on the wire as 32 raw bytes.
- `--token <base64>` uses the given value; wrong length or bad base64 is a `TokenError`.
- `AuthToken::verify()` uses `subtle::ConstantTimeEq`. It deliberately has no `PartialEq`/`Eq`, so every comparison takes the timing-safe path.
- `Debug` prints `AuthToken("[REDACTED]")`; after the single startup display the raw value never appears in logs, metrics, errors or health responses.
- Per session: generated at coordinator startup, valid until shutdown; no rotation, refresh or expiry.
- Worker sources: `--token` wins over env `RELATIVIST_TOKEN`.
- `security::write_token_file` writes a generated token to `./relativist-token` (`--token-file` changes it), mode `0600` under `#[cfg(unix)]`.
- **Pitfall:** on non-Unix (Windows) the file gets platform-default permissions (documented limitation); protect it by other means.
