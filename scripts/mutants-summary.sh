#!/usr/bin/env bash
# Summarise a cargo-mutants `mutants.out` directory as Markdown (Q4).
#
# Usage:
#   scripts/mutants-summary.sh <mutants.out dir> [--exit <cargo-mutants exit code>]
#   scripts/mutants-summary.sh <mutants.out dir> [--exit <code>] --field status|missed|timeout
#
# Status is one of (a tool never reports an empty result as ok):
#   ok     mutants were generated and tested; counts, score and the missed list follow
#   empty  nothing was tested: zero mutants, or cargo-mutants produced no output
#          and exited 0 (empty diff, or a diff that touches no code under test)
#   error  the run cannot be trusted: no/invalid outcomes.json, or the unmutated
#          baseline failed
#
# The report is informative: this script always exits 0 (a missing argument
# exits 64). Whether a missed mutant should fail anything is not decided here.
# Output depends only on the input directory (sorted, no clocks), so the same
# input gives the same bytes.
#
# Source of the format: cargo-mutants 27.1 `mutants.out/outcomes.json`, an
# `outcomes` array whose items have `scenario` ("Baseline" or {"Mutant": {name,
# ...}}) and `summary` (Success | CaughtMutant | MissedMutant | Unviable |
# Timeout | Failure).
set -u -o pipefail
export LC_ALL=C

MAX_LISTED=50

dir=""
code=""
field=""
while [ $# -gt 0 ]; do
  case "$1" in
    --exit) code="${2:-}"; shift 2 ;;
    --field) field="${2:-}"; shift 2 ;;
    *) dir="$1"; shift ;;
  esac
done
if [ -z "$dir" ]; then
  echo "usage: $0 <mutants.out dir> [--exit <code>] [--field status|missed|timeout]" >&2
  exit 64
fi

status="ok"
reason=""
caught=0 missed=0 unviable=0 timeout=0
missed_list="" timeout_list=""
outcomes="$dir/outcomes.json"

if [ ! -f "$outcomes" ]; then
  if [ "$code" = "0" ]; then
    status="empty"
    reason="cargo-mutants exited 0 without producing any output: the diff was empty or touches no code under test. Nothing was checked."
  else
    status="error"
    reason="no \`outcomes.json\` in \`$dir\`${code:+ (cargo-mutants exit code $code)}."
  fi
elif ! jq -e '.outcomes | type == "array"' "$outcomes" > /dev/null 2>&1; then
  status="error"
  reason="\`outcomes.json\` is not valid cargo-mutants output."
else
  baseline=$(jq -r '[.outcomes[] | select(.scenario == "Baseline") | .summary] | first // "Success"' "$outcomes")
  count() { jq -r --arg s "$1" '[.outcomes[] | select(.scenario != "Baseline" and .summary == $s)] | length' "$outcomes"; }
  names() { jq -r --arg s "$1" '.outcomes[] | select(.scenario != "Baseline" and .summary == $s) | .scenario.Mutant.name' "$outcomes" | tr -d '`' | sort -u; }
  caught=$(count CaughtMutant)
  missed=$(count MissedMutant)
  unviable=$(count Unviable)
  timeout=$(count Timeout)
  missed_list=$(names MissedMutant)
  timeout_list=$(names Timeout)
  if [ "$baseline" != "Success" ]; then
    status="error"
    reason="the unmutated baseline did not pass its tests (\`$baseline\`); no mutant result can be trusted. The required gate reports the failing test."
  elif [ $((caught + missed + unviable + timeout)) -eq 0 ]; then
    status="empty"
    reason="zero mutants were generated for this change. This is not a pass: nothing was checked."
  fi
fi

total=$((caught + missed + unviable + timeout))

if [ -n "$field" ]; then
  case "$field" in
    status) echo "$status" ;;
    missed) echo "$missed" ;;
    timeout) echo "$timeout" ;;
    *) echo "unknown field: $field" >&2; exit 64 ;;
  esac
  exit 0
fi

echo "## Mutation testing (informative)"
echo
echo "**Status:** \`$status\`"
echo
if [ -n "$reason" ]; then
  echo "$reason"
  echo
fi

if [ "$status" = "ok" ]; then
  tested=$((caught + missed))
  if [ "$tested" -gt 0 ]; then
    score=$(awk -v c="$caught" -v t="$tested" 'BEGIN { printf "%.1f%%", 100 * c / t }')
  else
    score="n/a"
  fi
  echo "| caught | missed | unviable | timeout | total |"
  echo "|---:|---:|---:|---:|---:|"
  echo "| $caught | $missed | $unviable | $timeout | $total |"
  echo
  echo "Score: **$score** (caught / (caught + missed); unviable and timeout are not counted)."
  echo
  list_section() { # title, newline-separated names
    local title="$1" names="$2" n shown
    n=$(printf '%s\n' "$names" | grep -c . || true)
    [ "$n" -gt 0 ] || return 0
    echo "**$title ($n):**"
    echo
    printf '%s\n' "$names" | grep . | head -n "$MAX_LISTED" | while IFS= read -r line; do
      echo "- \`$line\`"
    done
    if [ "$n" -gt "$MAX_LISTED" ]; then
      shown=$MAX_LISTED
      echo "- ... and $((n - shown)) more (see the \`mutants.out\` artifact of this run)"
    fi
    echo
  }
  list_section "Missed mutants" "$missed_list"
  list_section "Timed out" "$timeout_list"
  if [ "$missed" -eq 0 ] && [ "$timeout" -eq 0 ]; then
    echo "No mutant survived."
    echo
  elif [ "$missed" -eq 0 ]; then
    echo "No mutant was missed, but $timeout timed out: those were not judged either way."
    echo
  fi
  echo "A missed mutant means no unit test failed when the code was changed this way: either the behaviour is untested or an assertion is too weak. This report is informative: it never fails a check."
fi
exit 0
