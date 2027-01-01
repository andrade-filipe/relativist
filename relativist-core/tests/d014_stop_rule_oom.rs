//! IT-0707-04 (d): the stop rule recognises a child that the kernel killed for memory.
//!
//! The OOM killer ends a process with SIGKILL. These tests end a real child with that same signal,
//! and read its exit status the two ways a caller can see it: as a signal, or as the code 137 that
//! a shell reports. They do not exhaust the memory of the machine, which would let the kernel pick
//! another process to kill.
//!
//! `cfg(unix)` only: the exit code Windows uses is covered by the unit tests in `bench::stop_rule`.

#![cfg(unix)]

mod common;

use common::d014_helpers::rep;
use relativist_core::bench::stop_rule::{ChildExit, StopReason, StopRule};
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, ExitStatus};
use std::time::Duration;

fn run_sh(script: &str) -> ExitStatus {
    Command::new("sh")
        .args(["-c", script])
        .status()
        .expect("sh must start")
}

/// Wall time and memory stay below their limits, so only the exit of the child can stop the run.
fn check(child_exit: ChildExit) -> Option<StopReason> {
    let rule = StopRule {
        wall_budget: Duration::from_secs(300),
        memory_fraction_max: 0.80,
    };
    rule.check(&rep(1_000, 60, 8 * 1024 * 1024 * 1024, 0.50, child_exit))
}

#[test]
fn a_child_ended_by_sigkill_stops_the_run() {
    let status = run_sh("kill -KILL $$");
    let signal = status.signal().expect("the child must end by a signal");

    assert_eq!(check(ChildExit::Killed { signal }), Some(StopReason::Oom));
}

#[test]
fn a_sigkill_reported_by_a_shell_stops_the_run() {
    let status = run_sh("sh -c 'kill -KILL $$'; exit $?");
    let code = status.code().expect("the shell must exit with a code");

    assert_eq!(check(ChildExit::NonZero { code }), Some(StopReason::Oom));
}

#[test]
fn a_child_ended_by_another_signal_does_not_stop_the_run() {
    let status = run_sh("kill -TERM $$");
    let signal = status.signal().expect("the child must end by a signal");

    assert_eq!(check(ChildExit::Killed { signal }), None);
}
