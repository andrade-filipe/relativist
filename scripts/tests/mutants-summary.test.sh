#!/usr/bin/env bash
# Unit tests for scripts/mutants-summary.sh. Run: bash scripts/tests/mutants-summary.test.sh
# Needs bash and jq only. The fixtures are cargo-mutants 27.1 outcomes.json
# files with the volatile fields (paths, timings, argv) trimmed away: all-caught
# and some-missed derive from a real run of a scratch crate (all-caught has its
# two survivors flipped to caught by hand); timeout-unviable, baseline-failed,
# only-baseline and invalid-json are HAND-EDITED from it (summaries changed, a
# backtick injected into a name, header counters not recomputed). The script
# reads only `.outcomes[].scenario/.summary`, never the header counters.
set -u
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
script="$here/../mutants-summary.sh"
fx="$here/fixtures/mutants-summary"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

pass=0
fail=0
check() { # description, condition-exit-code
  if [ "$2" -eq 0 ]; then
    pass=$((pass + 1))
  else
    fail=$((fail + 1))
    echo "FAIL: $1"
  fi
}
has() { printf '%s\n' "$1" | grep -qF -- "$2"; }
lacks() { ! printf '%s\n' "$1" | grep -qF -- "$2"; }

run() { bash "$script" "$@"; }

# 1. some missed: status ok, counts, score, the missed list names both survivors, exit 0.
out=$(run "$fx/some-missed"); rc=$?
check "some-missed exits 0" "$rc"
has "$out" '**Status:** `ok`'; check "some-missed status ok" $?
has "$out" '| 7 | 2 | 0 | 0 | 9 |'; check "some-missed counts" $?
has "$out" 'Score: **77.8%**'; check "some-missed score" $?
has "$out" '`src/lib.rs:1:34: replace is_even -> bool with true`'; check "some-missed lists survivor 1" $?
has "$out" '`src/lib.rs:2:34: replace * with + in double`'; check "some-missed lists survivor 2" $?
has "$out" '**Missed mutants (2):**'; check "some-missed heading" $?
lacks "$out" 'No mutant survived'; check "some-missed does not claim a clean run" $?

# 2. all caught: ok, 100%, says so, no missed list.
out=$(run "$fx/all-caught"); rc=$?
check "all-caught exits 0" "$rc"
has "$out" '**Status:** `ok`'; check "all-caught status ok" $?
has "$out" 'Score: **100.0%**'; check "all-caught score" $?
has "$out" 'No mutant survived'; check "all-caught says no survivor" $?
lacks "$out" 'Missed mutants'; check "all-caught has no missed list" $?

# 3. zero mutants (outcomes.json with the baseline only): empty, never ok.
out=$(run "$fx/only-baseline"); rc=$?
check "only-baseline exits 0" "$rc"
has "$out" '**Status:** `empty`'; check "zero mutants is empty" $?
lacks "$out" '`ok`'; check "zero mutants is not ok" $?
has "$out" 'not a pass'; check "zero mutants says it is not a pass" $?

# 4. no output dir: cargo-mutants exited 0 (empty diff, nothing under test) -> empty; any other code -> error.
out=$(run "$work/missing" --exit 0); rc=$?
check "missing dir with exit 0 exits 0" "$rc"
has "$out" '**Status:** `empty`'; check "missing dir with exit 0 is empty" $?
out=$(run "$work/missing" --exit 1); rc=$?
check "missing dir with exit 1 exits 0" "$rc"
has "$out" '**Status:** `error`'; check "missing dir with exit 1 is error" $?
has "$out" 'exit code 1'; check "error names the exit code" $?
out=$(run "$work/missing"); rc=$?
check "missing dir without exit code exits 0" "$rc"
has "$out" '**Status:** `error`'; check "missing dir without exit code is error" $?

# 5. baseline failure and invalid JSON are errors, exit 0, no counts claimed as ok.
out=$(run "$fx/baseline-failed"); rc=$?
check "baseline-failed exits 0" "$rc"
has "$out" '**Status:** `error`'; check "baseline failure is error" $?
has "$out" 'baseline'; check "baseline failure says why" $?
out=$(run "$fx/invalid-json"); rc=$?
check "invalid-json exits 0" "$rc"
has "$out" '**Status:** `error`'; check "invalid json is error" $?

# 6. timeouts and unviable are counted apart and excluded from the score; a backtick in a name cannot break the code span.
out=$(run "$fx/timeout-unviable"); rc=$?
check "timeout-unviable exits 0" "$rc"
has "$out" '| 1 | 1 | 1 | 1 | 4 |'; check "timeout-unviable counts" $?
has "$out" 'Score: **50.0%**'; check "timeout-unviable score ignores unviable and timeout" $?
has "$out" '**Timed out (1):**'; check "timeout list present" $?
has "$out" '`src/lib.rs:1:36: replace % with / in is_even`'; check "backtick stripped from mutant name" $?

# 7. long lists are capped and say how many were left out.
mkdir -p "$work/many"
jq -n '{outcomes: ([{scenario:"Baseline", summary:"Success"}] + [range(0;60) | {scenario:{Mutant:{name:("src/a.rs:\(.):1: replace f with \(.)")}}, summary:"MissedMutant"}])}' > "$work/many/outcomes.json"
out=$(run "$work/many"); rc=$?
check "many-missed exits 0" "$rc"
has "$out" '**Missed mutants (60):**'; check "many-missed counts all 60" $?
has "$out" '... and 10 more'; check "many-missed notes the 10 left out" $?
n=$(printf '%s\n' "$out" | grep -c '^- `src/a.rs')
[ "$n" -eq 50 ]; check "many-missed lists exactly 50 (got $n)" $?

# 7b. timeouts without any missed mutant: must not claim "No mutant survived".
mkdir -p "$work/timeouts-only"
jq -n '{outcomes: [{scenario:"Baseline", summary:"Success"}, {scenario:{Mutant:{name:"src/a.rs:1:1: replace f with 0"}}, summary:"CaughtMutant"}, {scenario:{Mutant:{name:"src/a.rs:2:1: replace g with 0"}}, summary:"Timeout"}]}' > "$work/timeouts-only/outcomes.json"
out=$(run "$work/timeouts-only"); rc=$?
check "timeouts-only exits 0" "$rc"
has "$out" '**Status:** `ok`'; check "timeouts-only status ok" $?
lacks "$out" 'No mutant survived'; check "timeouts-only does not claim a clean run" $?
has "$out" '1 timed out'; check "timeouts-only says the timeout was not judged" $?
[ "$(run "$work/timeouts-only" --field timeout)" = "1" ]; check "--field timeout" $?

# 8. --field prints the bare value (used by the workflow).
[ "$(run "$fx/some-missed" --field status)" = "ok" ]; check "--field status" $?
[ "$(run "$fx/some-missed" --field missed)" = "2" ]; check "--field missed" $?
[ "$(run "$fx/only-baseline" --field status)" = "empty" ]; check "--field status empty" $?
[ "$(run "$work/missing" --exit 0 --field status)" = "empty" ]; check "--field status, no output, exit 0" $?

# 9. usage error without a directory.
bash "$script" > /dev/null 2>&1; rc=$?
[ "$rc" -eq 64 ]; check "no argument exits 64 (got $rc)" $?

# 10. determinism: same input, same bytes.
a=$(run "$fx/timeout-unviable"); b=$(run "$fx/timeout-unviable")
[ "$a" = "$b" ]; check "same input gives the same bytes" $?

echo "mutants-summary: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
