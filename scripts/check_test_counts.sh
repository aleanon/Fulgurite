#!/usr/bin/env bash
# No integration-test binary may list zero tests without saying why
# (M43/T43.9, docs/plan-gate-hygiene.md §0 rule 4).
#
# A `#![cfg(..)]` at the top of a tests/ file compiles the whole file out
# when the cfg is false -- and cargo still builds and runs the empty
# binary, reports `0 passed`, and the run is green. Cargo's feature
# unification decides which cfgs are true, so a file can be emptied by a
# change in a different crate's manifest. That is how the golden gates ran
# nowhere: `tests/golden.rs` is `#![cfg(not(feature = "fonts"))]`, and
# every `--workspace` build turns `fonts` on (R17-F1).
#
# This builds the same selection `just dev-shape` tests (`--no-run`, so it
# is free after that recipe), runs every `tests/*.rs` binary with `--list`,
# and fails on any that lists zero tests unless scripts/zero-tests.allow
# names it. An allow entry is `package/test: reason`, and a reason of
# exactly `justfile` is CHECKED: the justfile must contain a line running
# `-p package ... --test test`, i.e. the binary is empty here because it
# runs alone somewhere else -- remove that line and the allowance lapses.
# And an allowance is itself checked (M94/T94.16, R-h-gates-5): one whose
# binary lists tests here, or (in the dev-shape selection) names no
# binary, is stale and fails.
#
# Since M94 (R-h-close-28) it also refuses a binary that lists every one
# of its tests under `--list --ignored` too: cargo-nextest skips what that
# answer names, so such a binary is counted and never run. A `harness =
# false` main that ignores the flag is the case (agent_transport was).
#
# **Alone, too** (M95/T95.19, R-i-gates-6, the owner's Q9): `--alone
# CRATE` counts one library built alone, as `just test-crates` builds it,
# against scripts/zero-tests-alone.allow, whose entries need a reason (the
# `#![cfg(feature)]` the crate's default build leaves off) and are judged
# both ways for that crate: an unlisted zero-test binary fails, and so
# does an entry whose binary lists tests alone or is not built alone.
# Before it `test-crates` counted passes and failures only, and 25 of
# fulgurite-shell's 191 binaries listed zero tests there unremarked.
#
#   check_test_counts.sh               the dev-shape selection
#   check_test_counts.sh --alone CRATE one crate alone (test-crates)
#   check_test_counts.sh ARGS...       another cargo selection
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

ALLOW=scripts/zero-tests.allow
sel=("$@")
judge=""
if [ "${1:-}" = --alone ]; then
    [ -n "${2:-}" ] || { echo "test-counts: --alone needs a crate" >&2; exit 2; }
    ALLOW=scripts/zero-tests-alone.allow
    sel=(-p "$2")
    judge="--alone $2"
fi
[ "${#sel[@]}" -gt 0 ] || { sel=(--workspace --exclude fulgurite-wgpu); judge=--judge-absent; }

# cargo's stderr is kept, and its tail printed on failure: CI at 89e3f7d
# failed here with only an exit code, and the cause could not be recovered.
errf=$(mktemp)
json=$(cargo test -q "${sel[@]}" --no-run --message-format=json 2>"$errf")
rc=$?
[ "$rc" -eq 0 ] || { echo "test-counts: cargo test --no-run failed (exit $rc)" >&2; tail -20 "$errf" >&2; rm -f "$errf"; exit 1; }
rm -f "$errf"

printf '%s\n' "$json" | python3 scripts/lib/test_counts.py "$ALLOW" $judge
