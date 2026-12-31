---
type: guide
description: "Fix advisories by lockfile-only cargo update within semver, stop and report if Cargo.toml must change, then verify with cargo deny and tests."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L217-L272" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Branch `feature/w0-advisories`; modify `Cargo.lock`, create `deny.toml`.

1. Baseline: `cargo deny --all-features check advisories 2>&1 | grep -cE '^error\['`. Expected 15 (12 vulnerabilities, 1 unsound, 2 unmaintained), plus 2 `warning[yanked]`.
2. Open the two decision issues for the ignored advisories.
3. `cargo update -p rustls -p rustls-webpki -p serde_json -p rkyv -p crossbeam-epoch -p tokio -p fastrand -p pin-project-lite`. `git diff --stat Cargo.toml relativist-*/Cargo.toml` must be empty. If an advisory needs a semver-major requirement change, **stop and report** the crate and version.
4. Write `deny.toml` with the two ignores and nothing else.
5. `cargo deny --all-features check advisories` exits 0 with `advisories ok`; `cargo build --all-targets && cargo test --lib` green; record the rustls version (must be ≥ 0.23.46).
6. `git commit -m "build(deps): fix 12 advisories, 1 unsound and 2 yanked crates" -- Cargo.lock deny.toml`, `git push -u origin feature/w0-advisories && gh pr create --base develop --title "build(deps): fix the vulnerable dependency set" --body "<before/after deny output, the two ignores with issue links>"`.
7. Only after that PR is open, close Dependabot PRs #29 #30 #31 #32 #33 #34 #35 with "Superseded by #<this PR> (lockfile refresh) or by W1's grouped Dependabot config." (reversible: they can be reopened).
