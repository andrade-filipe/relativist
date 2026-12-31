---
type: rule
description: "Partly out of date, open the note: SPEC-15 R19 requires relativist update to verify the release's SHA256 checksum before installing it to the canonical per-user directory."
sources: [{ resource: "90037db:docs/reference/cli.md#L327-L393" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:03Z" }
---
**Since the switch to `AGENTS.md`:** The update command verifies the checksum only when `SHA256SUMS` downloads and lists the artifact, and otherwise warns, skips verification and carries on (`relativist-core/src/commands.rs:1064-1089`).

`relativist update` (SPEC-15 R19; `--check` only checks) gets the latest release with `gh` (private repos) or `curl` (public), must verify its SHA256 checksum against the published `SHA256SUMS` before installing, installs to `%LOCALAPPDATA%\relativist\bin` (Windows) or `~/.relativist/bin` (Unix) and adds it to PATH if needed.

The other commands in that section of `docs/reference/cli.md` (`completions`, `encoders`/`codecs`, `decode`) are documented there.
