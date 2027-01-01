---
type: fact
description: "W0 fixed hidden logs, the missing TCP connect timeout, vulnerable dependencies and dead Extended Tests, one PR each, with five review traps."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L1-L46" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
---
Goal: clear the debt every later gate would trip on. No new tooling; new gates arrive in W1. Four independent fixes, one `feature/*` branch and PR to `develop` each; `branch-policy.yml` enforces GitFlow-lite. Task 0 is the maintainer's and runs in parallel. Stack: Rust 1.96.0 (pinned in `rust-toolchain.toml`), tokio, tracing/tracing-subscriber, cargo-deny, GitHub Actions, `gh`. Design: §7.1 U0, §7.3 O0, §7.4 Q0–Q1, §7.5 C1, §8 W0; baseline numbers in §3. Executed with `superpowers:subagent-driven-development` or `superpowers:executing-plans`, checkbox steps.

Review traps:
1. A shell `RUST_LOG` must still override the default filter (existing `EnvFilter::try_from_default_env()` path); the test covers the default only and must not set the env var.
2. A reachable host that refuses must fail fast with `ConnectionLost`, not wait for the timeout (`test_connect_refused_fails_fast`).
3. Daemon mode (`connect_with_retry(.., None)`) must keep retrying after a timeout (`test_retry_continues_after_timeout`).
4. No semver-major upgrade through `cargo update`: use `cargo update -p` within existing requirements; a major means stop and report.
5. Fixed Extended Tests must fail when a real test fails: no `continue-on-error` on the default-features step.
