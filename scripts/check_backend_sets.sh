#!/usr/bin/env bash
# check_backend_sets.sh -- a consumer who names one windowing back end
# links only that one (M92/T92.20, docs/plan-goal-fixes-d06e7bec.md; the
# plan's stop rule, §3 clause 2, reads row 1).
#
# The window crate takes winit, softbuffer and accesskit_winit with
# `default-features = false` and forwards their back ends as `x11`,
# `wayland`, `kms` and relatives. A dependency edit that drops one
# `default-features = false`, or a new dependency whose own defaults turn
# a back end on again, changes nothing a build or a test can see: the
# crate graph is the only thing that moves. So this reads the graph.
#
# Each row is `cargo tree -p <crate> -e normal --prefix none` for one
# feature set, deduplicated (K2's method, docs/plan-iced-roadmap.md), and
# the number of crates of each family in it beside its bound:
#
#   wayland   wayland-*, smithay-*, sctk-*, calloop-wayland-source
#   x11       x11rb*, x11-dl, tiny-xlib, as-raw-xcb-connection
#   csd       tiny-skia*, ab_glyph*  (the Adwaita decoration stack's
#             rasteriser and font stack)
#   drm       drm* (softbuffer's KMS presenter)
#
# A bound of 0 is only worth something if the pattern can match, so every
# family that is bounded at 0 somewhere is bounded ABOVE 0 in a row that
# must contain it (the default set, or the row with the feature on).
#
# **Two leaks are named, not hidden**, and each is a row: `arboard` pulls
# x11rb into a Wayland-only build that keeps `clipboard`, and wgpu-hal
# pulls wayland-sys into an X11-only build that takes `gpu`, until T92.21
# forwards wgpu's back ends. They are asserted as they are, so the day
# one closes this fails and the manifests' notes get corrected.
#
# `--locked --offline`, no compile, so it runs in `just static`. Only
# cargo's stdout is read (scripts/check_default_crates.sh says why), and a
# `cargo tree` that fails is that, never a pass.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

RE_wayland='^(wayland|smithay|sctk|calloop-wayland)'
RE_x11='^(x11rb|x11-dl|tiny-xlib|as-raw-xcb-connection)'
RE_csd='^(tiny-skia|ab_glyph)'
RE_drm='^drm'

fail=0
# row LABEL PACKAGE "CARGO ARGS" FAMILY=BOUND...   BOUND is `0` or `+` (above 0)
row() {
    local label=$1 pkg=$2 args=$3 out n re spec fam bound line ok
    shift 3
    # shellcheck disable=SC2086
    out=$(cargo tree -p "$pkg" -e normal --prefix none --locked --offline $args 2>/dev/null) && [ -n "$out" ] || {
        echo "check_backend_sets: cargo tree failed for $pkg [$args] -- not a pass" >&2
        fail=1; return
    }
    out=$(printf '%s\n' "$out" | sed 's/ (\*)$//' | sort -u)
    line="$label: $pkg [$args]: $(wc -l <<<"$out") crates;"
    ok=1
    for spec in "$@"; do
        fam=${spec%%=*}; bound=${spec#*=}
        re="RE_$fam"
        n=$(grep -cE "${!re}" <<<"$out" || true)
        if [ "$bound" = 0 ]; then
            line="$line $fam $n / bound 0;"
            [ "$n" -eq 0 ] || { ok=0; echo "check_backend_sets: $label: $n $fam crates in $pkg [$args], bound 0: $(grep -E "${!re}" <<<"$out" | sed -E 's/ v[0-9].*//' | paste -sd' ')" >&2; }
        else
            line="$line $fam $n / bound above 0;"
            [ "$n" -gt 0 ] || { ok=0; echo "check_backend_sets: $label: no $fam crate in $pkg [$args], bound above 0 -- the pattern matches nothing there, so its bound of 0 elsewhere proves nothing" >&2; }
        fi
    done
    echo "check_backend_sets: $line"
    [ "$ok" -eq 1 ] || fail=1
}

W=fulgurite-winit
N=--no-default-features

# T92.20's three written-out rows.
row "1 X11 only"            $W "$N --features x11"            wayland=0 csd=0 drm=0 x11=+
row "2 X11 only, a11y"      $W "$N --features x11,a11y"       wayland=0 csd=0 drm=0 x11=+
row "3 Wayland only"        $W "$N --features wayland"        x11=0 csd=0 drm=0 wayland=+
# The default set (decision D7): both display servers, no decoration
# stack, no KMS. Also the positive control for `wayland` and `x11`.
row "4 default"             $W ""                             wayland=+ x11=+ csd=0 drm=0
# The positive controls for `csd` and `drm`: each feature brings its own.
row "5 decorations on"      $W "--features wayland-csd-adwaita" csd=+ drm=0
row "6 KMS on"              $W "--features kms"               drm=+ csd=0
# The named leaks.
row "7 leak: clipboard"     $W "$N --features wayland,clipboard" x11=+
row "8 leak: the GPU"       $W "$N --features x11,gpu"        wayland=+

exit "$fail"
