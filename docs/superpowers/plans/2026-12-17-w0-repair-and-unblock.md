# W0 — Repair and Unblock Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Clear the debt every later gate would trip on: the hidden-logs bug, the missing TCP connect
timeout, the vulnerable dependency set and the dead Extended Tests tier.

**Architecture:** Four independent fixes, one `feature/*` branch and one PR to `develop` each (GitFlow-lite,
enforced by `branch-policy.yml`). No new tooling: W0 repairs what exists; the new gates arrive in W1.
Task 0 is the maintainer's and runs in parallel.

**Tech Stack:** Rust 1.96.0 (pinned in `rust-toolchain.toml`), tokio, tracing / tracing-subscriber,
cargo-deny, GitHub Actions, `gh`.

**Spec:** `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` (§7.1 U0, §7.4 O0, §7.5 Q0–Q1,
§7.5 C1, §8 W0). Baseline numbers: §3 of the same file.

## Global Constraints

- Branches: `feature/w0-<slug>` from `origin/develop`; PR into `develop`. **Never push to or merge into
  `develop`/`main`**: the maintainer merges.
- Every PR passes the existing gates: `cargo fmt --all -- --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --lib`.
- Heavy commands run under the machine lock:
  `taskset -c 0-3 flock ~/.cache/zeno/suite-lanes.lock cargo <cmd>` (the laptop has ~4 useful cores).
- Commit with pathspec: `git commit -m "…" -- <paths>`; Conventional Commits; no force push.
- Public repo: nothing about the maintainer's employer, clients or other private products in code,
  commits or PR text.
- No new dependency in W0.
- Every PR body says: **Showcase?** no (no UI) · **Live tracking?** no (W4 owns observability).

## Review Focus

1. `RUST_LOG` set in the developer's shell must still override the default filter → covered by the
   existing `EnvFilter::try_from_default_env()` path; Task 1 tests the default only, and must not set the env var.
2. A connect to a reachable host that **refuses** must still fail fast with `ConnectionLost`, not wait for
   the timeout → Task 2, `test_connect_refused_fails_fast`.
3. Daemon mode (`connect_with_retry(.., None)`) must keep retrying after a timeout, not give up → Task 2,
   `test_retry_continues_after_timeout`.
4. A dependency bump that needs a semver-major upgrade must not slip in through `cargo update` → Task 3
   step 3: `cargo update -p` only within the existing requirements; a major is a stop-and-report.
5. The fixed Extended Tests must fail when a real test fails (no `continue-on-error` creeping onto the
   default-features step) → Task 4, step 6.

---

### Task 0: Maintainer prerequisites (U0) — human

**Owner:** the maintainer. Agents do not run these.

- [ ] **Step 1: Update `gh` and grant project scopes** (local `gh` is 2.46; issue types and fields need ≥ 2.108)

```bash
type -p curl >/dev/null || sudo apt install -y curl
curl -fsSL https://cli.github.com/packages/githubcli-archive-keyring.gpg | sudo dd of=/usr/share/keyrings/githubcli-archive-keyring.gpg
echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" | sudo tee /etc/apt/sources.list.d/github-cli.list > /dev/null
sudo apt update && sudo apt install -y gh
gh auth refresh -s project,read:project
```

- [ ] **Step 2: Verify**

Run: `gh --version && gh project list --owner andrade-filipe`
Expected: version ≥ 2.108; the project list prints (empty is fine) without a scope error.

- [ ] **Step 3: Confirm in the browser** Settings → Planning: issue types and issue fields are available
  for the personal account; tell the session the account plan (Free / Pro): W1 depends on it.

---

### Task 1: Default log filter targets the real crate (O0)

**Branch:** `feature/w0-log-filter`

**Files:**
- Modify: `relativist-core/src/observability/tracing_init.rs` (`DEFAULT_LOG_FILTER` and its tests)

**Interfaces:**
- Produces: `pub const DEFAULT_LOG_FILTER: &str` with every target prefixed `relativist_core::` (same
  per-module levels as today: coordinator, worker, partition, observability, security = `info`;
  reduction, protocol, net = `warn`; catch-all `warn`).

- [ ] **Step 1: Write the failing test** in the `tests` module of `tracing_init.rs`

```rust
#[test]
fn test_default_filter_emits_coordinator_info() {
    let buf = std::sync::Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
    let writer = { let b = buf.clone(); move || TestWriter(b.clone()) };
    let subscriber = tracing_subscriber::registry()
        .with(EnvFilter::new(DEFAULT_LOG_FILTER))
        .with(tracing_subscriber::fmt::layer().with_writer(writer).with_ansi(false));
    tracing::subscriber::with_default(subscriber, || {
        tracing::info!(target: "relativist_core::coordinator", "probe-coordinator-info");
        tracing::info!(target: "relativist_core::reduction", "probe-reduction-info");
    });
    let out = String::from_utf8(buf.lock().unwrap().clone()).unwrap();
    assert!(out.contains("probe-coordinator-info"), "coordinator INFO must pass the default filter");
    assert!(!out.contains("probe-reduction-info"), "reduction stays at WARN by default");
}
```

`TestWriter` is a small `io::Write` wrapper over `Arc<Mutex<Vec<u8>>>` defined in the test module.
Also add `test_default_filter_targets_this_crate`: every comma-separated directive except the trailing
`warn` starts with `concat!(env!("CARGO_CRATE_NAME"), "::")`.

- [ ] **Step 2: Run to verify both fail**

Run: `cargo test -p relativist-core --lib observability::tracing_init`
Expected: FAIL — `coordinator INFO must pass the default filter`, and the prefix test fails on `relativist::`.

- [ ] **Step 3: Fix `DEFAULT_LOG_FILTER`** — replace the `relativist::` prefix with `relativist_core::`;
  update `test_default_log_filter_contains_expected_targets` to the new strings.

- [ ] **Step 4: Run to verify they pass, plus the gates**

Run: `cargo test -p relativist-core --lib observability && cargo clippy --all-targets --all-features -- -D warnings`
Expected: PASS, no warnings.

- [ ] **Step 5: Commit, push, open the PR to `develop`**

```bash
git commit -m "fix(observability): default log filter targets relativist_core" -- relativist-core/src/observability/tracing_init.rs
git push -u origin feature/w0-log-filter
gh pr create --base develop --title "fix(observability): default log filter targets relativist_core" --body "<what/why, the failing-then-passing test, Showcase/Tracking lines>"
```

---

### Task 2: TCP connect timeout (Q0)

**Branch:** `feature/w0-connect-timeout`

**Files:**
- Modify: `relativist-core/src/protocol/config.rs` (field + default + its tests)
- Modify: `relativist-core/src/protocol/tcp.rs` (`TcpTransport::connect` + tests)
- Modify: `relativist-core/src/protocol/worker.rs` (`test_connect_with_retry_max_one` uses a short timeout)

**Interfaces:**
- Produces: `TransportConfig { pub connect_timeout: Duration, .. }`, default `Duration::from_secs(10)`.
  Every existing struct literal already ends in `..TransportConfig::default()`, so no call site breaks.
- Produces: `TcpTransport::connect` returns `Err(ProtocolError::Timeout { phase: "connect", elapsed })`
  when the timeout fires; other errors stay `ProtocolError::ConnectionLost(io_err)`.
- Consumes: `connect_with_retry` (unchanged) already treats any `Err` as a failed attempt.

- [ ] **Step 1: Measure first (spec Q0).** In the latest green `ci.yml` run on `develop`, read the `test
  result … finished in Ns` line of the `Test (library)` step:
  `gh run list -w ci.yml -b develop -s success -L1` then `gh api repos/andrade-filipe/relativist/actions/jobs/<job>/logs`.
  Record N in the PR body. (Locally, on WSL2 mirrored networking, `127.0.0.1:1` hangs ~127 s on SYN
  retries; on a GitHub runner it is expected to be refused at once. Either way the code lacks a timeout.)

- [ ] **Step 2: Write the failing tests** in `tcp.rs`'s test module

```rust
#[tokio::test]
async fn test_connect_times_out_on_blackhole() {
    // 192.0.2.0/24 is TEST-NET-1 (RFC 5737): never routed, packets are dropped or rejected.
    let addr: SocketAddr = "192.0.2.1:9".parse().unwrap();
    let cfg = TransportConfig { connect_timeout: Duration::from_millis(300), ..TransportConfig::default() };
    let mut t = TcpTransport::new(addr, cfg);
    let start = std::time::Instant::now();
    let res = tokio::time::timeout(Duration::from_secs(5), t.connect()).await
        .expect("connect must not hang past its own timeout");
    assert!(res.is_err());
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[tokio::test]
async fn test_connect_refused_fails_fast() {
    // Bind then drop a listener to get a local port that refuses.
    let port = { std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port() };
    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
    let cfg = TransportConfig { connect_timeout: Duration::from_secs(10), ..TransportConfig::default() };
    let start = std::time::Instant::now();
    let res = tokio::time::timeout(Duration::from_secs(15), TcpTransport::new(addr, cfg).connect()).await.unwrap();
    assert!(matches!(res, Err(ProtocolError::ConnectionLost(_)) | Err(ProtocolError::Timeout { .. })));
    assert!(start.elapsed() < Duration::from_secs(11));
}
```

And in `config.rs` tests: `test_default_connect_timeout_is_10s` → `assert_eq!(TransportConfig::default().connect_timeout, Duration::from_secs(10))`.
And in `worker.rs` tests: `test_retry_continues_after_timeout` — `connect_with_retry(&mut t, Some(2))`
against `192.0.2.1:9` with `connect_timeout = 100 ms`, under `tokio::time::pause()` is **not** usable
(real sockets), so assert instead that the error message says `after 2 attempts` and the whole call
returns within `100 ms × 2 + INITIAL_DELAY (1 s) + 2 s` margin.

- [ ] **Step 3: Run to verify they fail**

Run: `cargo test -p relativist-core --lib protocol:: -- connect`
Expected: compile error `no field connect_timeout` (that is the failing state).

- [ ] **Step 4: Implement**
  - `config.rs`: add the field with a doc comment ("Upper bound on a single TCP connect attempt.
    Ignored for non-TCP backends."), default 10 s.
  - `tcp.rs`: wrap `TcpStream::connect(self.bind_addr)` in `tokio::time::timeout(self.config.connect_timeout, …)`;
    on elapse return `ProtocolError::Timeout { phase: "connect", elapsed: self.config.connect_timeout }`
    and log at `warn` with `addr`.
  - `worker.rs`: in `test_connect_with_retry_max_one`, build the transport with
    `connect_timeout: Duration::from_millis(500)`; the assertion on `ConnectionLost` stays (the retry
    wrapper maps every failure to it).

- [ ] **Step 5: Run to verify, and time the formerly slow test**

Run: `cargo test -p relativist-core --lib -- connect --nocapture` then
`cargo test -p relativist-core --lib test_connect_with_retry_max_one -- --exact` and read `finished in`.
Expected: PASS; `test_connect_with_retry_max_one` finishes in < 2 s locally (was 133 s).

- [ ] **Step 6: Full lib suite, gates, commit, PR**

Run: `taskset -c 0-3 flock ~/.cache/zeno/suite-lanes.lock cargo test --lib` → 1730+ passed, 0 failed;
the whole step should drop by ~130 s from the 174 s baseline.

```bash
git commit -m "fix(protocol): bound TCP connect with a 10 s timeout" -- relativist-core/src/protocol/config.rs relativist-core/src/protocol/tcp.rs relativist-core/src/protocol/worker.rs
git push -u origin feature/w0-connect-timeout && gh pr create --base develop --title "fix(protocol): bound TCP connect with a 10 s timeout" --body "<CI timing from step 1, local before/after, tests, Showcase/Tracking lines>"
```

---

### Task 3: Vulnerable dependency set (Q1)

**Branch:** `feature/w0-advisories`

**Files:**
- Modify: `Cargo.lock`
- Create: `deny.toml` (advisories section only; Q2 in W1 adds licenses/bans/sources)

**Interfaces:**
- Produces: `deny.toml` with `[advisories]` and an `ignore` list of exactly two entries, each with
  `reason` and an expiry date in the reason text (`… review by 2027-03-17`):
  `RUSTSEC-2025-0141` (bincode 2, unmaintained — it is the wire format; decision issue linked) and
  `RUSTSEC-2025-0134` (rustls-pemfile, unmaintained — replaceable by `rustls-pki-types` PEM parsing; issue linked).

- [ ] **Step 1: Reproduce the baseline**

Run: `cargo deny --all-features check advisories 2>&1 | grep -cE '^error\['`
Expected: 15 (12 vulnerabilities, 1 unsound, 2 unmaintained), plus 2 `warning[yanked]`.

- [ ] **Step 2: Open the two decision issues** (they are linked from `deny.toml`):
  "Wire format: bincode 2 is unmaintained (RUSTSEC-2025-0141)" with options (accept with expiry /
  migrate to `bitcode`, `postcard` or `rkyv` / vendor) and labels `needs-clarification`, `human-only`;
  "Replace rustls-pemfile with rustls-pki-types PEM parsing" with label `good first issue`.

- [ ] **Step 3: Update within the existing semver requirements**

```bash
cargo update -p rustls -p rustls-webpki -p serde_json -p rkyv -p crossbeam-epoch -p tokio -p fastrand -p pin-project-lite
```

Then `git diff --stat Cargo.toml relativist-*/Cargo.toml` must be empty. If an advisory needs a
`Cargo.toml` requirement change (semver-major), **stop and report** the crate and the required version.

- [ ] **Step 4: Write `deny.toml`** with the two ignores from the Interfaces block (and nothing else).

- [ ] **Step 5: Verify**

Run: `cargo deny --all-features check advisories` → exit 0, `advisories ok`.
Run: `cargo build --all-targets && cargo test --lib` → green. Record rustls version (must be ≥ 0.23.46).

- [ ] **Step 6: Commit, PR, close stale Dependabot PRs**

```bash
git commit -m "build(deps): fix 12 advisories, 1 unsound and 2 yanked crates" -- Cargo.lock deny.toml
git push -u origin feature/w0-advisories && gh pr create --base develop --title "build(deps): fix the vulnerable dependency set" --body "<before/after deny output, the two ignores with issue links>"
```

Close Dependabot PRs #29 #30 #31 #32 #33 #34 #35 with the comment
"Superseded by #<this PR> (lockfile refresh) or by W1's grouped Dependabot config." (reversible: they can
be reopened). Do **not** close them before this PR is open.

---

### Task 4: Revive Extended Tests (C1)

**Branch:** `feature/w0-extended-tests`

**Root cause (found 2026-12-17):** 16/16 runs failed at
`relativist-core/tests/spec22_streaming_no_recycle.rs:287` — `it_0591_05_…` asserts that `ci.yml` contains
the literal `cargo test\n`, but `ci.yml` now runs `cargo test --lib`. Then GitHub disabled the schedule
(`disabled_inactivity`). Other failures may hide behind this one: `cargo test` stops at the first failing
test binary.

**Files:**
- Modify: `relativist-core/tests/spec22_streaming_no_recycle.rs` (the brittle assertion)
- Modify: `.github/workflows/ci.yml`, `.github/workflows/extended-tests.yml` (drop `dtolnay/rust-toolchain@stable`)
- Possibly modify: test files that fail in step 2 (only for test-side brittleness)

- [ ] **Step 1: Fix the brittle assertion.** Replace the literal check with: at least one line of
  `ci.yml` whose trimmed text starts with `run: cargo test` does **not** contain `streaming-no-recycle`,
  and at least one does. Keep the test's name and its intent comment.

- [ ] **Step 2: Find every other failure in the full suite**

Run: `taskset -c 0-3 flock ~/.cache/zeno/suite-lanes.lock cargo test --no-fail-fast 2>&1 | tee /tmp/ext-full.log | grep -E '^test .* FAILED|test result: FAILED'`
Expected: list of failures (possibly empty after step 1). For each: if the test is brittle about the
environment or about file text, fix the test; if it reveals a product bug, **do not fix it here**: open
an issue (`bug`, with the failing output) and mark the test `#[ignore = "issue #N"]`.

- [ ] **Step 3: Also run the feature column**

Run: `cargo test --no-fail-fast --features streaming-no-recycle` → same treatment as step 2.

- [ ] **Step 4: Drop the redundant toolchain step.** Remove the `dtolnay/rust-toolchain@stable` lines
  (`ci.yml` ×2, `extended-tests.yml` ×1): `rustup` on the runner honours `rust-toolchain.toml`
  (1.96.0, with clippy and rustfmt). Keep `Swatinem/rust-cache`.

- [ ] **Step 5: Commit, push, run Extended Tests on the branch**

```bash
git commit -m "fix(ci): revive Extended Tests" -- relativist-core/tests/spec22_streaming_no_recycle.rs .github/workflows/ci.yml .github/workflows/extended-tests.yml <other test files>
git push -u origin feature/w0-extended-tests
gh workflow enable extended-tests.yml
gh workflow run extended-tests.yml --ref feature/w0-extended-tests
```

Wait for the run in the background (`gh run watch <id> --exit-status` with `run_in_background`).
Expected: `Full test suite (default features)` and `(streaming-no-recycle feature)` succeed.

- [ ] **Step 6: Guard against a silent pass.** `grep -n 'continue-on-error' .github/workflows/extended-tests.yml`
  must show it only on the `--ignored` smoke step.

- [ ] **Step 7: Retire the phantom workflow and open the PR**

```bash
gh workflow disable 269475618   # .github/workflows/docker-bench-smoke.yml: registered, file no longer exists
gh pr create --base develop --title "fix(ci): revive Extended Tests" --body "<root cause, run link, issues opened in step 2>"
```

---

## Done for W0 (design §8)

- `cargo deny check advisories` clean except the two documented ignores (Task 3).
- Extended Tests green on `workflow_dispatch` (Task 4).
- Lib test step measured on CI; locally ~130 s faster than the 174 s baseline (Task 2).
- Default logs show coordinator INFO (Task 1).
- The four PRs open against `develop`; the maintainer merges.

**Cost:** ~4 Sonnet implementer sessions + 1 reviewer; local CPU ≈ 3 full lib suites + 2 full
`--no-fail-fast` suites (≈ 25 min under the lock); Actions minutes free (public repo).
