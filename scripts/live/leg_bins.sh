# shellcheck shell=bash
# **Build every leg's binary before the first leg runs** -- M102/T102.13
# (R-g-close-52, R-g-close-28). Sourced by live scripts.
#
# A script that built between its legs compiled whatever the tree held by
# then, so a source edit made during the run failed a later leg. Several
# legs build one package with different features into one output path, so
# building them all first needs each kept apart: `leg_bin` builds and
# copies the result to `$LEG_BINS/NAME`, which the leg then launches.
#
#   LEG_SCRIPT=a11y-drive . scripts/live/leg_bins.sh
#   leg_bin counter target/release/counter-window -- --release -q -p counter-window --features a11y,agent
#   $LAUNCH --leg counter-window --exe "$LEG_BINS/counter" ...
#
# `scripts/check_builds_before_legs.py` counts a `leg_bin` call as a build.
LEG_BINS="target/leg-bins/${LEG_SCRIPT:?set LEG_SCRIPT before sourcing leg_bins.sh}"
leg_bin() { # NAME BUILT -- CARGO-BUILD-ARGS...
    local name=$1 built=$2
    shift 2
    [ "${1:-}" = -- ] && shift
    cargo build "$@"
    mkdir -p "$LEG_BINS"
    cp "$built" "$LEG_BINS/$name"
}
