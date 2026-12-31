---
type: guide
description: "Partly out of date, open the note: Verify a doc/move-only reorganization with build, test, fmt, clippy, a link grep, license-name consistency and `reproduce_article` command accuracy."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-25-open-source-launch-readiness-design.md#L50-L82,L178-L194" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The whole `cargo test` must never be run on a developer machine; `./check.sh` is the judge (it covers fmt, clippy, build and library tests), other tests are run by file with `cargo test --test <name>`, and the full suite runs only in CI (AGENTS.md, check.sh).

Workstreams run in dependency order and each ends green.

1. `cargo build --release` and `cargo test` succeed (sanity only when no source was touched).
2. `cargo fmt --check` and `cargo clippy` unaffected.
3. `git status` clean of stray junk; `git ls-files | wc -l` materially reduced (backups dropped).
4. Grep sweep: all links to moved docs resolve.
5. New governance files present and consistent, with the license name matching everywhere.
6. `reproduce_article/README.md` commands are accurate against the moved scripts and results.
