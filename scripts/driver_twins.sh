#!/usr/bin/env bash
# `just driver-twins`: what the frame driver costs a firmware, RE-MEASURED
# -- M92/T92.30 (docs/plan-goal-fixes-d06e7bec.md; docs/seams-decision.md
# §1; R-g-emb-5).
#
# T92.30 ported the interactive firmware's session onto
# fulgurite::driver::Driver under a kill rule: the driver twin's `.text`
# may exceed the completed hand-assembled twin's by at most K4 (550 B on
# the gated `size` profile). It measured several times that, so the kill
# fired, no gated firmware runs on the driver, and R-g-emb-5 closed as
# decided against (docs/results-embedded.md, "The frame driver, on a
# firmware", owns the figures).
#
# This keeps that decision checkable. It builds the two twins
# (fixtures/embedded/src/bin/firmware_twin_{hand,driver}.rs) on the gated
# profile and prints both `.text` figures and their difference beside the
# bound. Three things are held:
#
#   1. the twins do the same work: fixtures/embedded/tests/driver.rs
#      holds their folds equal, and runs first, so the difference is not
#      the price of two different sessions;
#   2. both link what they exist to price -- the driver twin holds
#      `driver::Driver` code and the hand twin holds none (read from the
#      names build, where a symbol keeps its name);
#   3. THE DECISION STILL STANDS: the difference is above the bound. If
#      a later change brings it to the bound or under, this FAILS, because
#      the reason no firmware runs on the driver is gone and R-g-emb-5
#      should be reopened. A recorded "no" that nothing re-reads is how a
#      decision outlives its evidence.
#
# DRIVER_TWINS_BOUND overrides the bound, for showing the check both ways
# (scripts/selftest has no plant for this: it is a measurement of two
# linked binaries, run by `just firmware`).
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

./scripts/probe.sh thumb || exit $?
# shellcheck source=lib/firmware.sh
source scripts/lib/firmware.sh

BOUND=${DRIVER_TWINS_BOUND:-550}
rc=0
fail() { echo "driver-twins: $*" >&2; rc=1; }

out=$(./scripts/tests_ran.sh cargo test -q -p embedded --test driver the_twins_do_the_same_work 2>&1) \
    || { echo "$out"; echo "driver-twins: the twins' folds differ, so their sizes compare two different sessions" >&2; exit 1; }
echo "driver-twins: the twins' folds are equal (fixtures/embedded/tests/driver.rs)"

PROFILE=${FULGURITE_FIRMWARE_PROFILE:-$FIRMWARE_GATED_PROFILE}
prof=$(firmware_profile_args) || exit 1
text_of() { size -A "$1" | awk '$1 == ".text" {print $2}'; }
# shellcheck disable=SC2086
hand_bin=$(firmware_build_one firmware_twin_hand $prof) || exit 1
# shellcheck disable=SC2086
drv_bin=$(firmware_build_one firmware_twin_driver $prof) || exit 1
hand=$(text_of "$hand_bin"); drv=$(text_of "$drv_bin")
if [ -z "$hand" ] || [ -z "$drv" ]; then
    echo "driver-twins: could not read .text from $hand_bin or $drv_bin" >&2
    exit 1
fi

# Names, from the opt-level 3 build (scripts/lib/firmware.sh, "WHY THERE
# IS A NAMES BUILD"): under `size` LTO inlines the driver into its caller.
names_args=$(firmware_profile_args "$FIRMWARE_NAMES_PROFILE") || exit 1
# shellcheck disable=SC2086
hand_names=$(firmware_build_one firmware_twin_hand $names_args) || exit 1
# shellcheck disable=SC2086
drv_names=$(firmware_build_one firmware_twin_driver $names_args) || exit 1
count() { nm -C "$1" 2>/dev/null | grep -c 'fulgurite::driver::Driver<' || true; }
in_drv=$(count "$drv_names"); in_hand=$(count "$hand_names")
echo "driver-twins: driver::Driver symbols ($FIRMWARE_NAMES_PROFILE build): $in_drv in the driver twin (floor 1), $in_hand in the hand twin (bound 0)"
[ "$in_drv" -ge 1 ] || fail "the driver twin links no driver::Driver symbol -- it is not on the driver"
[ "$in_hand" -eq 0 ] || fail "the hand twin links $in_hand driver::Driver symbols -- it is not hand-assembled"

delta=$((drv - hand))
echo "driver-twins: profile $PROFILE: by hand $hand B, on the driver $drv B: +$delta B (K4 bound $BOUND)"
if [ "$delta" -gt "$BOUND" ]; then
    echo "driver-twins: the driver costs a firmware $delta B over hand assembly, $((delta - BOUND)) B past the bound: T92.30's kill stands, and the firmwares keep their own loop"
else
    fail "the driver now costs a firmware $delta B over hand assembly, within the $BOUND B bound: T92.30's kill no longer holds. Reopen R-g-emb-5 (docs/plan-goal-fixes-d06e7bec.md, T92.30) and re-measure docs/results-embedded.md, \"The frame driver, on a firmware\""
fi
exit "$rc"
