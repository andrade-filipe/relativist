---
type: decision
description: "Partly out of date, open the note: `cargo-deny` gates licenses, bans and sources on every PR, while RustSec advisories run weekly and open a tracking issue so they do not block unrelated PRs."
sources: [{ resource: "90037db:docs/MAINTAINER-GITHUB-SETUP.md#L202-L259" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `ci.yml` and its `Dependencies (cargo-deny)` job are gone, and licenses, bans and sources are now checked by the `deny` step of `./check.sh` under the required `line / check`, while `.github/dependabot.yml` already exists (`check.sh`, `docs/MAINTAINER-GITHUB-SETUP.md` §6).

- `deny.toml` holds the policy. The `Dependencies (cargo-deny)` job in `ci.yml` checks licenses, bans and sources on every PR and is a required check (update branch protection to the new check name after its first run).
- RustSec advisories: `deny-advisories.yml`, weekly or manual (`simulate_failure` is a dry run), opens or updates a tracking issue instead of blocking unrelated PRs.
- Dependabot: Settings → Code security and analysis → alerts and security updates. `.github/dependabot.yml` for `cargo` is optional; `dependabot/*` branches are whitelisted by `branch-policy`.
- Enable secret scanning and push protection (free for public repos).
- Enable Private vulnerability reporting (same settings page): it activates the "Report a vulnerability" button that `SECURITY.md` points to.
