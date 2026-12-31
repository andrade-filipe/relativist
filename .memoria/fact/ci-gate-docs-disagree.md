---
type: fact
description: "The docs understate and misstate the CI gate: as of 2026-12-26 the aggregator needs six jobs, and library tests run on default features, `streaming-no-recycle` and, for `security::` only, `tls`."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L268-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:54Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:54Z" }
status: deprecated
superseded_by: "../fact/what-enters-develop.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `ci.yml` and the pre-push hook are gone, and `./check.sh` is the one judge, run in CI as `line / check`, with the docs pointing to it (check.sh, .github/workflows/pr.yml, docs/TESTING.md, CONTRIBUTING.md).

- `CODING_STANDARDS.md:12-20` says CI enforces the full `cargo test`, and clippy without `--all-targets`; the PR template repeats both.
- CI, `CLAUDE.md:15` and `CONTRIBUTING.md:97-103` say `cargo test --lib` and clippy with `--all-targets`.
- `CONTRIBUTING.md:34` and `:168` speak of "three gates". The aggregator needs six jobs (`ci.yml:159`): `gate`, `gate-streaming-no-recycle`, `gate-tls`, `build`, `deny` and `kb`, with doctests, semgrep, cargo-deny, the release build and the xtask tests. On 2026-12-24 it needed five (then at `ci.yml:138`).
- "On every feature profile" (`CONTRIBUTING.md:169`) is wrong: tests run on the default features, on `streaming-no-recycle` and, for the `security::` library tests only, on `tls` (`gate-tls`).
- `CONTRIBUTING.md:134-135` says the pre-push hook runs fmt and clippy; it also runs the library tests.
- `CONTRIBUTING.md:118` asks for stable Rust; the repo pins 1.96.0.
