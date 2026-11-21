#!/usr/bin/env bash
# The core's `a11y` and `observe` ADD: no crate has to mirror them, and
# none changes shape under them (M92/T92.23: R-g-feat-4, R-g-feat-9,
# R-g-api-7, R-g-close-6).
#
# What this replaced. A widget's `observe` impl was gated on a feature of
# the widget crate's own, so a graph with the core's feature on and that
# one off built a working agent, or screen reader, that reported every
# widget as `GenericContainer` (M30). M48/T48.9 and M54/T54.1 made
# fulgurite-widgets refuse to compile in that graph, and this script
# showed the refusal both ways. The refusal was the seam admitting it
# existed: it made two of the window crate's own features unusable
# together, and a third-party widget crate had the same seam and no
# guard. The impls are written inside `fulgurite::a11y_items!` and
# `fulgurite::observe_items!` now, which decide where the feature lives.
#
# Four claims, each with its accepting direction beside it:
#   1. fulgurite-widgets builds with the core's feature on and its own
#      forward not named (the graph the assertion refused), and with it
#      named.
#   2. In that graph a widget of fulgurite-widgets and a widget of a
#      crate with NO such feature (fixtures/widget-ext) both publish a
#      role. The tests are named, so zero tests run is a failure.
#   3. A hand-written `impl Node` that omits `node_count!()` is refused
#      with E0046 naming `node_count`, with the core's `observe` and
#      without it. Before M92 it built without and failed with.
#   4. The same crate without that impl builds both ways.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

log=$(mktemp)
trap 'rm -f "$log"' EXIT
fail() { echo "feature-seam: FAIL -- $*" >&2; tail -20 "$log" >&2; exit 1; }

for f in a11y observe; do
    cargo check -q -p fulgurite-widgets --features "fulgurite/$f" >"$log" 2>&1 \
        || fail "fulgurite-widgets does not build with the core's $f on and its own forward not named"
    cargo check -q -p fulgurite-widgets --features "$f" >"$log" 2>&1 \
        || fail "fulgurite-widgets does not build with --features $f"
    echo "feature-seam: fulgurite-widgets builds with fulgurite/$f, and with its own $f"
done

# 2. `widget-ext` names fulgurite-widgets with default features and the
# core with `a11y`, as dev-dependencies: the core's on, nobody's mirror.
want=(a_widget_with_no_feature_of_its_own_speaks_when_the_core_does
      a_framework_widget_speaks_without_its_own_feature_named)
cargo test -q -p widget-ext --test speaks -- --nocapture >"$log" 2>&1 \
    || fail "a widget is silent in a graph with the core's a11y on: $(grep -m1 -E 'published no role|assertion' "$log" || true)"
for t in "${want[@]}"; do
    # `-q` prints a dot per finished test, and with two tests running at
    # once a dot can land at the start of the other's printed line
    # (".speaks: ..."), which a plain `^speaks` missed (`just ci 43b19152`,
    # selftest-build's seam-node-count-gated plant red for that reason).
    grep -qE "^\.*speaks: $t: role " "$log" || fail "the test $t did not run (no 'speaks: $t' line)"
    echo "feature-seam: $(grep -m1 -E "^\.*speaks: $t: role " "$log" | sed 's/^\.*//')"
done

# 3 and 4. `omit-node-count` turns on an impl that leaves the line out.
for extra in "" ",fulgurite/observe"; do
    with=${extra:+ with fulgurite/observe}; with=${with:- without fulgurite/observe}
    if cargo check -q -p widget-ext --features "omit-node-count$extra" >"$log" 2>&1; then
        fail "an impl Node without node_count!() built$with / expected E0046"
    fi
    msg=$(grep -m1 -E '^error\[E0046\].*missing: `node_count`' "$log" || true)
    [ -n "$msg" ] || fail "the omitted impl failed$with, but not with E0046 naming node_count"
    echo "feature-seam: omitted node_count refused$with: $msg"
    cargo check -q -p widget-ext ${extra:+--features "${extra#,}"} >"$log" 2>&1 \
        || fail "widget-ext itself does not build$with"
    echo "feature-seam: widget-ext builds$with"
done
