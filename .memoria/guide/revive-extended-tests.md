---
type: guide
description: "Partly out of date, open the note: To revive Extended Tests, run the full suite in both feature columns, fix only test brittleness, re-enable the workflow and check `continue-on-error` cannot fake a pass."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L273-L330" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:27Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:27Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The whole `cargo test` must no longer be run on a developer machine; both feature columns run only in CI, weekly or by manual dispatch, as `./check.sh suite suite-streaming` (`AGENTS.md`, `check.sh`, `.github/workflows/extended-tests.yml`).

1. `taskset -c 0-3 cargo test --no-fail-fast 2>&1 | tee /tmp/ext-full.log | grep -E '^test .* FAILED|test result: FAILED'`, then `cargo test --no-fail-fast --features streaming-no-recycle`.
2. Brittle about environment or file text: fix the test. Product bug: **do not fix it here**; open a `bug` issue with the output and mark `#[ignore = "issue #N"]`.
3. Remove `dtolnay/rust-toolchain@stable` (`ci.yml` ×2, `extended-tests.yml` ×1): the runner's `rustup` honours `rust-toolchain.toml` (1.96.0, clippy and rustfmt). Keep `Swatinem/rust-cache`.
4. Commit only the touched files (`git commit -m "fix(ci): revive Extended Tests" -- <files>`), push, `gh workflow enable extended-tests.yml`, `gh workflow run extended-tests.yml --ref feature/w0-extended-tests`, wait in the background (`gh run watch <id> --exit-status` with `run_in_background`). Both `Full test suite (default features)` and `(streaming-no-recycle feature)` must succeed.
5. `grep -n 'continue-on-error' .github/workflows/extended-tests.yml` must show it only on the `--ignored` smoke step.
6. `gh workflow disable 269475618` (`.github/workflows/docker-bench-smoke.yml`: registered, file gone).
7. `gh pr create --base develop --title "fix(ci): revive Extended Tests"` with root cause, run link and issues opened.
