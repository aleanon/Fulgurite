#!/usr/bin/env bash
# tests_ran.sh [--passed N] CMD... -- run a `cargo test` that selects its
# tests by name, and fail unless it ran at least one (or exactly N)
# (M94/T94.15, R-h-gates-3).
#
#   ./scripts/tests_ran.sh cargo test -q -p showcase --features shaping shaping_shot
#
# WHY. A name filter that matches nothing is not an error to cargo: a
# renamed test, a moved module or a cfg that compiles it out leaves
# `test result: ok. 0 passed; ...; N filtered out` and exit 0, and the
# gate line went green without running. `check_test_counts.sh` cannot see
# it, because the binary still lists its other tests. This sums the
# `N passed` of every `test result:` line CMD printed to stdout and
# refuses fewer than one (or other than `--passed N`), naming the command.
# CMD's stdout is passed through, so a pipe after this still reads it; the
# count goes to stderr. `scripts/check_filtered_tests.sh` (in `just
# static`) holds every name-filtered `cargo test` line to this.
set -uo pipefail

want=""
if [ "${1:-}" = --passed ]; then want=$2; shift 2; fi
[ "$#" -gt 0 ] || { echo "usage: tests_ran.sh [--passed N] CMD..." >&2; exit 2; }

out=$(mktemp); trap 'rm -f "$out"' EXIT
"$@" | tee "$out"
rc=${PIPESTATUS[0]}
[ "$rc" -eq 0 ] || exit "$rc"
n=$(grep -aoE 'test result: [A-Za-z]+\. [0-9]+ passed' "$out" | awk '{s += $4} END {print s + 0}')
if [ -n "$want" ]; then
    echo "tests-ran: $n passed (want exactly $want): $*" >&2
    [ "$n" -eq "$want" ] || { echo "tests-ran: FAIL -- \`$*\` ran $n tests, not $want: its name filter selects something else" >&2; exit 1; }
else
    echo "tests-ran: $n passed (bound >= 1): $*" >&2
    [ "$n" -ge 1 ] || { echo "tests-ran: FAIL -- \`$*\` ran no test: a name filter that matches nothing runs nothing and exits 0" >&2; exit 1; }
fi
