#!/usr/bin/env bash
# The one place a gate decides whether FULGURITE_ALLOW_SKIP=1 lets it skip,
# and the one place that tells `just ci` it did (M94/T94.14, R-h-gates-2).
#
#   requirement.sh WHO WHAT            prints 1: the requirement holds.
#                                      Under FULGURITE_ALLOW_SKIP=1 prints 0,
#                                      says so, and records the skip.
#   requirement.sh --skipped WHO WHAT  a skip that HAPPENED (no display, no
#                                      lavapipe): under FULGURITE_ALLOW_SKIP=1
#                                      says so, records it and exits 0;
#                                      otherwise refuses and exits 77.
#
# The first form is for a recipe that turns a requirement into an
# environment variable a test reads (`FULGURITE_REQUIRE_FONTS=$(...)`):
#
#     FULGURITE_REQUIRE_FONTS=$(./scripts/requirement.sh dev-shape "system-face tests") cargo ...
#
# WHY. `scripts/ci.sh` used to recognise an accepted skip by a free-text
# marker in the step's log (`skipped (allowed)` or `FULGURITE_ALLOW_SKIP=1
# --`), which each recipe had to remember to print. `shell-debug-assertions`
# and `dev-shape` dropped the font requirement under FULGURITE_ALLOW_SKIP=1
# and printed neither, so an allow-skip run recorded both as `pass`, and
# `ci-verify --allow-skip` cited them as green (R-h-gates-2). A skip is now
# a line in the file FULGURITE_SKIP_RECORD names, which `ci.sh` sets per
# step and reads: `WHO: WHAT`. Outside `ci.sh` the variable is unset and
# only the message is printed. `scripts/check_skip_records.sh` (in `just
# static`) refuses any other reader of FULGURITE_ALLOW_SKIP, so a new gate
# cannot drop a requirement without going through here.
set -uo pipefail

skipped=0
if [ "${1:-}" = --skipped ]; then skipped=1; shift; fi
[ "$#" -eq 2 ] || { echo "usage: requirement.sh [--skipped] WHO WHAT" >&2; exit 2; }
who=$1; what=$2

record() {
    if [ -n "${FULGURITE_SKIP_RECORD:-}" ]; then
        printf '%s: %s\n' "$who" "$what" >> "$FULGURITE_SKIP_RECORD" || {
            echo "requirement: cannot write the skip record $FULGURITE_SKIP_RECORD" >&2; exit 2; }
    fi
}

if [ "${FULGURITE_ALLOW_SKIP:-}" = 1 ]; then
    if [ "$skipped" = 1 ]; then
        echo "$who: skipped (allowed) -- $what" >&2
    else
        echo "$who: FULGURITE_ALLOW_SKIP=1 -- $what may skip" >&2
        printf '0\n'
    fi
    record
    exit 0
fi
if [ "$skipped" = 1 ]; then
    echo "$who: skipped -- $what (exit 77; a skip is not a pass, FULGURITE_ALLOW_SKIP=1 accepts it)" >&2
    exit 77
fi
printf '1\n'
