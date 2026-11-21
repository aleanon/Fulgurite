#!/usr/bin/env bash
# check_backend_sets.sh -- a consumer who names one windowing back end, or
# one GPU back end, links only that one (M92/T92.20 and T92.21), and a
# consumer who leaves the software presenter out links no softbuffer
# (T92.22). docs/plan-goal-fixes-d06e7bec.md; the plan's stop rule, §3
# clause 2, reads rows 1 and 14.
#
# The window crate takes winit, softbuffer and accesskit_winit with
# `default-features = false` and forwards their back ends as `x11`,
# `wayland`, `kms` and relatives; the GPU crate does the same for wgpu
# (`vulkan`, `gles`, `metal`, `dx12`). A dependency edit that drops one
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
#   gles      glow, khronos-egl
#   vulkan    ash
#   softbuffer  softbuffer (the software presenter, behind `software`)
#   arboard   arboard (the clipboard; it has no Android or iOS back end)
#   rfd       rfd (the file pickers; likewise)
#   macros    fulgurite-macros, fulgurite-lss, syn, quote, proc-macro2,
#             unicode-ident (the derives and what they are built from,
#             behind the core's default-on `derive`; T92.25)
#
# A bound of 0 is only worth something if the pattern can match, so every
# family that is bounded at 0 somewhere is bounded ABOVE 0 in a row that
# must contain it (the default set, or the row with the feature on).
#
# **Two leaks are named, not hidden**, and each is a row: `arboard` pulls
# x11rb into a Wayland-only build that keeps `clipboard`, and wgpu's
# `gles` pulls wayland-sys into an X11-only build that takes `gpu` (every
# back end) instead of `gpu-vulkan`. They are asserted as they are, so
# the day one closes this fails and the manifests' notes get corrected.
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
RE_gles='^(glow|khronos-egl) '
RE_vulkan='^ash '
RE_softbuffer='^softbuffer '
RE_arboard='^arboard '
RE_rfd='^rfd '
RE_macros='^(fulgurite-macros|fulgurite-lss|syn|quote|proc-macro2|unicode-ident) '
RE_fontlib='^(fontdue|ttf-parser|rustybuzz) '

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
G=fulgurite-wgpu
N=--no-default-features

# T92.20's three written-out rows. Each names `software` since T92.22:
# a window on one display server and the software canvas.
row "1 X11 only"            $W "$N --features x11,software"            wayland=0 csd=0 drm=0 x11=+ softbuffer=+
row "2 X11 only, a11y"      $W "$N --features x11,software,a11y"       wayland=0 csd=0 drm=0 x11=+
row "3 Wayland only"        $W "$N --features wayland,software"        x11=0 csd=0 drm=0 wayland=+
# The default set: both display servers and the Adwaita decorations
# (the owner's decision of 2026-11-20, reversing D7's removal of them),
# no KMS. Also the positive control for `wayland`, `x11` and `csd`.
row "4 default"             $W ""                             wayland=+ x11=+ csd=+ drm=0 softbuffer=+
# The same set without the decorations: the feature, and nothing else in
# the default, brings tiny-skia and ab_glyph.
row "5 default, decorations off" $W "$N --features clipboard,software,x11,x11-dlopen,wayland,wayland-dlopen" csd=0 drm=0
# The positive control for `drm`: KMS brings its own.
row "6 KMS on"              $W "--features kms"               drm=+
# The named leaks.
row "7 leak: clipboard"     $W "$N --features wayland,software,clipboard" x11=+
row "8 leak: every GPU back end" $W "$N --features x11,gpu"   wayland=+
# T92.21: one GPU back end. `gpu-vulkan` closes leak 8.
row "9 X11 and Vulkan only" $W "$N --features x11,gpu-vulkan" wayland=0 gles=0 vulkan=+
row "10 Vulkan only"        $G "$N --features vulkan"         gles=0 wayland=0 vulkan=+
row "11 GLES only"          $G "$N --features gles"           vulkan=0 gles=+
row "12 every GPU back end" $G ""                             gles=+ vulkan=+
# T92.22: a window without the software presenter. Row 14 is the task's
# written-out row and the one the stop rule reads; rows 1 and 4 are its
# positive controls (softbuffer above 0 where `software` is on). Row 15:
# the display-server features forward to softbuffer with `?`, so every
# one of them together still brings none. Row 16: `kms` is softbuffer's
# own, so it turns `software` on.
row "14 GPU, no software presenter" $W "$N --features gpu,x11" softbuffer=0
row "15 both servers, one GPU back end, no software presenter" $W "$N --features x11,x11-dlopen,wayland,wayland-dlopen,gpu-vulkan,clipboard" softbuffer=0
row "16 KMS brings the presenter" $W "$N --features x11,kms" softbuffer=+ drm=+

# T92.24 (R-g-mob-7, R-g-close-5): the two phones. arboard has no back
# end for either and does not fail on iOS: it selects its X11
# implementation for every unix it does not know, so an iOS build with
# the default features listed 2 X11 crates (x11rb and x11rb-protocol)
# until the dependency was gated on the target. `rfd` has none
# either, and `dialogs` failed to type-check there inside it. `cargo tree
# --target` resolves the graph for a target and needs nothing installed.
# Positive controls: row 7 for arboard's x11rb, rows 19 and 22 below.
row "17 iOS, default features"     $W "--target aarch64-apple-ios"                 x11=0 arboard=0 wayland=0
row "18 Android, default features" $W "--target aarch64-linux-android --features winit/android-native-activity" x11=0 arboard=0
row "19 the host has the clipboard" $W ""                                          arboard=+
row "20 iOS, dialogs"              $W "--target aarch64-apple-ios --features dialogs" rfd=0
row "21 Android, dialogs"          $W "--target aarch64-linux-android --features dialogs,winit/android-native-activity" rfd=0
row "22 the host has the pickers"  $W "--features dialogs"                         rfd=+

# T92.25 (R-g-trait-13): the derives are a default feature of the core,
# not a mandatory dependency. A consumer whose widgets and application are
# written by hand takes the core, or the core and the widgets, without
# its defaults and compiles no proc-macro crate. Row 25 is the control:
# the default graph has all six, so the pattern can match.
row "23 the core without derive"    fulgurite          "$N --features alloc" macros=0
row "24 the widgets without derive" fulgurite-widgets  "$N --features alloc" macros=0
row "25 the core's default derives" fulgurite          ""                    macros=+

# M92/T92.26 (R-g-gpu-11): a window with no font library. The window crate
# without its `fonts`, and fixtures/baked-window, which draws a baked face
# through `Program::fonts_with` on that window: 0 fontdue, ttf-parser or
# rustybuzz. Row 28 is the positive control: the default window has them.
row "26 a window without fonts" $W "$N --features x11,software"          fontlib=0
row "27 a window drawing a baked face" baked-window ""                     fontlib=0
row "28 the default window's fonts"   $W ""                                fontlib=+

# wgpu's web back ends are not forwarded (decision D6). A feature is not a
# crate on a native target, so this row reads the feature graph.
web=$(cargo tree -p $G -e features --prefix none --locked --offline 2>/dev/null) || { echo "check_backend_sets: cargo tree -e features failed for $G -- not a pass" >&2; fail=1; }
n_web=$(grep -cE '^wgpu feature "(web|webgpu|webgl)"' <<<"$web" || true)
n_wgsl=$(grep -cE '^wgpu feature "wgsl"' <<<"$web" || true)
echo "check_backend_sets: 13 no web back end: $G []: wgpu web/webgpu/webgl features $n_web / bound 0; wgpu \"wgsl\" feature lines $n_wgsl / bound above 0"
[ "$n_web" -eq 0 ] || { echo "check_backend_sets: 13: wgpu is built with a web back end feature; it is taken with default-features = false and the web is not a target (D6)" >&2; fail=1; }
[ "$n_wgsl" -gt 0 ] || { echo "check_backend_sets: 13: no 'wgpu feature \"wgsl\"' line -- the pattern reads nothing, so the web bound of 0 proves nothing" >&2; fail=1; }

exit "$fail"
