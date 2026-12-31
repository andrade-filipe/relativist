---
type: guide
description: "Partly out of date, open the note: The vulnerable crates are fixed (#42; rustls is at 0.23.48) and a repo `deny.toml` replaced `cargo audit` (#48); the only advisory ignore left is bincode 2."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L278-L297" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:27Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:27Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `ci.yml` and its `deny` job are gone: `licenses bans sources` now runs as the `deny` step of `./check.sh` (`check.sh`), which the required `line / check` runs on PRs (`docs/MAINTAINER-GITHUB-SETUP.md` §4.3, §6).

Q1 (advisory cleanup) and Q2 (cargo-deny) were planned on 2026-12-17 and are recorded as done on `develop`: Q1 in #42, Q2 in #48.

**Q1, as planned** (agent; the bincode decision is human):
- `cargo update -p rustls` to ≥ 0.23.46 (Dependabot #34 only reaches 0.23.41).
- Also update serde_json, rkyv, crossbeam-epoch, rustls-webpki, tokio (unsound).
- Record bincode 2 and rustls-pemfile as `ignore` with reason and expiry; open a decision issue on the wire format.
- Close the 7 stale Dependabot PRs.
- Done: `cargo deny check advisories` is clean except the documented ignores.

**Q1, in place now:**
- `Cargo.lock` has rustls 0.23.48.
- The only advisory ignore in `deny.toml` is bincode 2 (`RUSTSEC-2025-0141`), with its reason and "review by 2027-03-17"; the wire format decision is tracked in issue #38.
- #42 also ignored rustls-pemfile. That entry is gone since #37, which replaced the crate with `rustls-pki-types`.

**Q2, as planned** (agent):
- Repo `deny.toml` with the proposed policy (`allow-wildcard-paths = true`), **replacing** the `cargo audit` job.
- `licenses`, `bans`, `sources` required on PRs; `advisories` scheduled, opening an issue, because a new advisory is independent of the PR (as `ci.yml` already says).
- Done: required job green, and the scheduled job opens an issue on a test advisory.

**Q2, in place now:**
- The `deny` job of `ci.yml`, `Dependencies (cargo-deny)`, checks `licenses bans sources` on every PR.
- `deny-advisories.yml` checks `advisories` weekly (Mondays 07:00 UTC) and, on failure, opens a tracking issue or comments on the open one.
