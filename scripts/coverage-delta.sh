#!/usr/bin/env bash
# Q5: coverage delta between two `cargo llvm-cov --json --summary-only` outputs.
#
# Usage: scripts/coverage-delta.sh <base.json|-> <head.json>
#
# Prints one Markdown comment body on stdout: the marker `<!-- coverage-delta -->`
# (the workflow upserts the PR comment by it), a title and one table with lines,
# regions and functions (base, head, delta in percentage points, 2 decimals).
#
# Status (never an empty result reported as ok):
#   - base missing (`-`, absent or empty file) -> "base: unavailable (status: empty)",
#     head figures only, exit 0. Expected until the first push to `develop`
#     publishes a `coverage-develop` artifact.
#   - head missing or not a llvm-cov summary -> "status: error" on stdout, exit 1.
#   - base present but unreadable (not a llvm-cov summary) -> "status: error", exit 1.
#
# Informative only: a coverage drop is never a failure here (the ratchet is a later
# slice). Needs jq and awk (no bc). Deterministic: no clock, no network, same input,
# same bytes.

set -u

MARKER='<!-- coverage-delta -->'
METRICS='lines regions functions'

usage() {
  echo "usage: $0 <base.json|-> <head.json>" >&2
}

if [ "$#" -ne 2 ]; then
  usage
  exit 2
fi
base=$1
head=$2

# Percent of one metric, or empty when the file is not a llvm-cov summary.
percent_of() { # file metric
  jq -r --arg m "$2" '.data[0].totals[$m].percent // empty' "$1" 2>/dev/null
}

is_summary() { # file
  [ -f "$1" ] && [ -s "$1" ] \
    && jq -e '.data[0].totals.lines.percent != null and .data[0].totals.regions.percent != null and .data[0].totals.functions.percent != null' "$1" >/dev/null 2>&1
}

print_error() {
  printf '%s\n' "$MARKER"
  printf '### Coverage delta\n\n'
  printf 'status: error: %s\n' "$1"
}

if ! is_summary "$head"; then
  print_error "head coverage is missing or not a cargo llvm-cov --json --summary-only output ($head)"
  exit 1
fi

have_base=1
if [ "$base" = "-" ] || [ ! -e "$base" ] || [ ! -s "$base" ]; then
  have_base=0
elif ! is_summary "$base"; then
  print_error "base coverage is not a cargo llvm-cov --json --summary-only output ($base)"
  exit 1
fi

printf '%s\n' "$MARKER"
printf '### Coverage delta\n\n'

if [ "$have_base" -eq 0 ]; then
  printf 'base: unavailable (status: empty)\n\n'
  printf '| metric | head |\n|---|---:|\n'
  for m in $METRICS; do
    h=$(percent_of "$head" "$m")
    awk -v m="$m" -v h="$h" 'BEGIN { printf "| %s | %.2f%% |\n", m, h }'
  done
else
  printf '| metric | base | head | delta (pp) |\n|---|---:|---:|---:|\n'
  for m in $METRICS; do
    b=$(percent_of "$base" "$m")
    h=$(percent_of "$head" "$m")
    awk -v m="$m" -v b="$b" -v h="$h" 'BEGIN { d = h - b; if (d > -0.005 && d < 0.005) d = 0; printf "| %s | %.2f%% | %.2f%% | %+.2f |\n", m, b, h, d }'
  done
fi

printf '\nInformative only: this never fails a pull request. Base is the latest push to `develop`.\n'
exit 0
