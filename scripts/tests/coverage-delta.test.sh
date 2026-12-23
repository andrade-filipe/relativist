#!/usr/bin/env bash
# Unit test for scripts/coverage-delta.sh. Needs bash, jq and awk (no bc).
# Run: scripts/tests/coverage-delta.test.sh   (exit 0 = all pass, exit 1 = any mismatch)
#
# Fixtures in scripts/tests/fixtures/llvm-cov-summary/ (not "coverage/": .gitignore
# ignores that name) keep the shape of a real
# `cargo llvm-cov --lib --json --summary-only` output, trimmed to one file.

set -u

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
script="$here/../coverage-delta.sh"
fx="$here/fixtures/llvm-cov-summary"

fail=0
pass=0

# check <name> <expected> <actual>
check() {
  if [ "$2" = "$3" ]; then
    pass=$((pass + 1))
    echo "ok   - $1"
  else
    fail=$((fail + 1))
    echo "FAIL - $1"
    echo "  expected:"
    printf '%s\n' "$2" | sed 's/^/    /'
    echo "  actual:"
    printf '%s\n' "$3" | sed 's/^/    /'
  fi
}

tail_note='Informative only: this never fails a pull request. Base is the latest push to `develop`.'

# 1. normal: lines +0.50, regions unchanged, functions +1.25 (rounding of -0.00 not needed)
expected=$(cat <<EOF
<!-- coverage-delta -->
### Coverage delta

| metric | base | head | delta (pp) |
|---|---:|---:|---:|
| lines | 80.00% | 80.50% | +0.50 |
| regions | 75.00% | 75.00% | +0.00 |
| functions | 70.00% | 71.25% | +1.25 |

$tail_note
EOF
)
actual=$("$script" "$fx/base.json" "$fx/head-normal.json"); code=$?
check "normal: table" "$expected" "$actual"
check "normal: exit 0" "0" "$code"

# 2. drop: a drop is shown with a minus sign and still exits 0 (informative)
expected=$(cat <<EOF
<!-- coverage-delta -->
### Coverage delta

| metric | base | head | delta (pp) |
|---|---:|---:|---:|
| lines | 80.00% | 79.00% | -1.00 |
| regions | 75.00% | 74.50% | -0.50 |
| functions | 70.00% | 70.00% | +0.00 |

$tail_note
EOF
)
actual=$("$script" "$fx/base.json" "$fx/head-drop.json"); code=$?
check "drop: table" "$expected" "$actual"
check "drop: exit 0 (never fails on a finding)" "0" "$code"

# 3. missing base, three spellings: '-', absent file, empty file
expected=$(cat <<EOF
<!-- coverage-delta -->
### Coverage delta

base: unavailable (status: empty)

| metric | head |
|---|---:|
| lines | 80.50% |
| regions | 75.00% |
| functions | 71.25% |

$tail_note
EOF
)
actual=$("$script" - "$fx/head-normal.json"); code=$?
check "missing base ('-'): table" "$expected" "$actual"
check "missing base ('-'): exit 0" "0" "$code"
actual=$("$script" "$fx/does-not-exist.json" "$fx/head-normal.json"); code=$?
check "missing base (absent file): table" "$expected" "$actual"
check "missing base (absent file): exit 0" "0" "$code"
empty=$(mktemp)
actual=$("$script" "$empty" "$fx/head-normal.json"); code=$?
check "missing base (empty file): table" "$expected" "$actual"
check "missing base (empty file): exit 0" "0" "$code"

# 4. sub-rounding delta must not print "-0.00"
tmp=$(mktemp)
jq '.data[0].totals.lines.percent = 79.999' "$fx/base.json" > "$tmp"
actual=$("$script" "$fx/base.json" "$tmp" | grep '^| lines')
check "tiny negative delta prints +0.00, not -0.00" "| lines | 80.00% | 80.00% | +0.00 |" "$actual"

# 5. own breakage: bad head or unreadable base -> status: error, exit 1
printf 'not json\n' > "$tmp"
actual=$("$script" "$fx/base.json" "$tmp"); code=$?
check "bad head: exit 1" "1" "$code"
case "$actual" in *"status: error"*) check "bad head: status: error" "ok" "ok" ;; *) check "bad head: status: error" "contains status: error" "$actual" ;; esac
actual=$("$script" "$fx/base.json" "$fx/missing-head.json"); code=$?
check "missing head: exit 1" "1" "$code"
actual=$("$script" "$tmp" "$fx/head-normal.json"); code=$?
check "unreadable base: exit 1 (not silently treated as empty)" "1" "$code"
case "$actual" in *"status: error"*) check "unreadable base: status: error" "ok" "ok" ;; *) check "unreadable base: status: error" "contains status: error" "$actual" ;; esac

# 6. usage
"$script" >/dev/null 2>&1; code=$?
check "no arguments: exit 2" "2" "$code"

# 7. determinism: same input, same bytes
a=$("$script" "$fx/base.json" "$fx/head-drop.json" | cksum)
b=$("$script" "$fx/base.json" "$fx/head-drop.json" | cksum)
check "deterministic output" "$a" "$b"

# 8. the harness itself fails on a mismatch
before=$fail
check "harness self-test (deliberate mismatch, expected FAIL line below)" "a" "b" >/dev/null
if [ "$fail" -eq $((before + 1)) ]; then
  fail=$before
  pass=$((pass + 1))
  echo "ok   - harness counts a mismatch"
else
  echo "FAIL - harness did not count a mismatch"
  fail=$((fail + 1))
fi

rm -f "$tmp" "$empty"
echo "$pass passed, $fail failed"
[ "$fail" -eq 0 ]
