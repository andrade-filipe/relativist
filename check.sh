#!/usr/bin/env bash
# The one judge: the same commands on a developer machine and in CI.
#
#   ./check.sh               what CI requires for a pull request
#   ./check.sh full          that, plus the slow suites, which CI runs once a week
#   ./check.sh <step>...     only these steps; the pre-commit hook runs `fmt`
#
# Exit code: 0 pass, 1 fail, 2 could not judge (a tool is missing or the arguments are wrong).
# Set CHECK_LOCK to a file path to allow one run at a time on this machine (needs flock).
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")" || exit 2

# Cheapest first, so that a simple mistake shows early.
PULL_REQUEST=(agents notes fmt semgrep deny clippy test test-streaming test-tls test-metrics doctest xtask kb build)
FULL=("${PULL_REQUEST[@]}" suite suite-streaming)

SEMGREP_VERSION=1.189.0 # CI reads it from here: .github/actions/setup
LOGS=target/check       # target/ is ignored by git

# --- steps: the commands that three workflows used to spell out, now in one place

# No ceiling: the owner approves each line of it (CODEOWNERS), with its size in sight.
step_agents()          { echo "AGENTS.md: $(wc -l < AGENTS.md) lines, read in every session"; }
step_notes()           { python3 -I .memoria/kb -d .memoria check; } # bad YAML, a broken link, a note without type or source
step_fmt()             { cargo fmt --all --check; }
step_clippy()          { cargo clippy --all-targets --all-features -- -D warnings; }
step_test()            { cargo nextest run --workspace --lib --no-fail-fast; }
step_test-streaming()  { cargo nextest run --lib --features streaming-no-recycle --no-fail-fast; }
step_test-tls()        { cargo nextest run -p relativist-core --lib --features tls security:: --no-fail-fast; }
step_test-metrics()    { cargo nextest run -p relativist-core --lib --features metrics observability:: metrics_port --no-fail-fast; }
step_doctest()         { cargo test --doc --workspace; }
step_xtask()           { cargo test -p xtask; }
step_deny()            { cargo deny --all-features check licenses bans sources; }
step_build()           { cargo build --release; }
step_suite()           { cargo test --no-fail-fast; }
step_suite-streaming() { cargo test --no-fail-fast --features streaming-no-recycle; }

# Project rules only: the registry pack (p/rust) never judged, it only informed.
step_semgrep() {
  semgrep scan --config .semgrep --error --metrics=off --max-target-bytes 0 --disable-version-check .
}

# `--strict` exits 0 on a graph with no node, so the summary line is read too.
step_kb() {
  local out code
  out=$(cargo xtask kb check --strict --format text)
  code=$?
  printf '%s\n' "$out"
  [ "$code" -eq 0 ] || return "$code"
  grep -qE '^kb: ok nodes=[1-9]' <<<"$out" || { echo "kb check examined no node"; return 1; }
}

# --- runner

# Prints what stops a step from running, or nothing.
missing_for() {
  command -v cargo >/dev/null || { echo "cargo is missing (install rustup)"; return; }
  case $1 in
    test | test-streaming | test-tls | test-metrics)
      command -v cargo-nextest >/dev/null || echo "cargo-nextest is missing (cargo install cargo-nextest --locked)" ;;
    deny)
      command -v cargo-deny >/dev/null || echo "cargo-deny is missing (cargo install cargo-deny --locked)" ;;
    semgrep)
      command -v semgrep >/dev/null || echo "semgrep is missing (pipx install semgrep==$SEMGREP_VERSION)" ;;
    suite | suite-streaming)
      [ "${CI:-}" = true ] || echo "it runs only in CI, once a week: it is too long for a developer machine" ;;
  esac
}

# Success prints one line. A failure prints the end of its log; in CI, the whole log.
run_step() {
  local name=$1 log=$LOGS/$1.log start=$SECONDS missing
  missing=$(missing_for "$name")
  if [ -n "$missing" ]; then
    echo "NOT JUDGED  $name: $missing"
    unjudged=1
    return
  fi
  # The slow suites (CI only) print as they run: a job killed at its time limit keeps the output.
  local live=0 code
  case $name in suite | suite-streaming) live=1 ;; esac
  if [ "$live" = 1 ]; then "step_$name" 2>&1 | tee "$log"; else "step_$name" >"$log" 2>&1; fi
  code=$? # pipefail: a failing step fails the pipe
  if [ "$code" -eq 0 ]; then
    echo "pass  $name ($((SECONDS - start))s)"
    return
  fi
  failed=1
  echo "FAIL  $name ($((SECONDS - start))s), log: $log"
  [ "$live" = 1 ] && return
  if [ "${CI:-}" = true ]; then cat "$log"; else tail -n 60 "$log"; fi
}

case ${1:-} in
  "")   steps=("${PULL_REQUEST[@]}") ;;
  full) steps=("${FULL[@]}") ;;
  -h | --help) sed -n '2,9p' "${BASH_SOURCE[0]}"; exit 2 ;;
  *)    steps=("$@") ;;
esac
for s in "${steps[@]}"; do
  declare -F "step_$s" >/dev/null || { echo "unknown step: $s (steps: ${FULL[*]})"; exit 2; }
done

mkdir -p "$LOGS" || exit 2
if [ -n "${CHECK_LOCK:-}" ]; then
  exec 9>"$CHECK_LOCK" && flock 9 || { echo "could not take the lock $CHECK_LOCK"; exit 2; }
fi

failed=0 unjudged=0
for s in "${steps[@]}"; do run_step "$s"; done

[ "$failed" -eq 0 ] || { echo "check: FAIL"; exit 1; }
[ "$unjudged" -eq 0 ] || { echo "check: NOT JUDGED, some steps did not run"; exit 2; }
echo "check: pass (${steps[*]})"
