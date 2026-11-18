#!/usr/bin/env bash
# `just backends`: every single back-end set of the window crate and of
# the GPU crate builds, lints and (where it has tests) passes them --
# M92/T92.20 and T92.21 (docs/plan-goal-fixes-d06e7bec.md). In
# `check-extra`.
#
# scripts/check_backend_sets.sh (`just static`) reads the crate GRAPH of
# each set and compiles nothing. This is the other half: a feature that is
# forwarded and never built rots, and the default build cannot show it,
# because the default has both display servers and every GPU back end.
#
# What it runs:
#
#   1. clippy, `-D warnings`, all targets, on each set in SETS;
#   2. the window crate's own tests on the X11-only and the Wayland-only
#      set (they open no window);
#   3. `examples/minimal` linked in release for X11 only and for Wayland
#      only WITHOUT the dlopen features, so the system libraries are
#      linked rather than loaded -- the one configuration a `cargo check`
#      cannot prove -- and each binary's dynamic section is read: the X11
#      build needs libX11 and no libwayland, the Wayland build the
#      reverse;
#   4. the GPU crate with no back end: it answers "no adapter", where
#      wgpu's own constructor panics;
#   5. the refusal: a Linux build with NO back end fails, and says which
#      features to name (the window crate's build script). Without that
#      message the failure is E0392 inside a softbuffer macro.
#
# Running a window on each set is `just live`'s live-gate-x11 and
# live-gate-wayland legs (scripts/live_gate.sh --windowing).
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

N=--no-default-features
SETS=(
    "fulgurite-winit|$N --features x11"
    "fulgurite-winit|$N --features wayland"
    "fulgurite-winit|$N --features x11,x11-dlopen,wayland,wayland-dlopen,wayland-csd-adwaita,kms,clipboard"
    "fulgurite-winit|$N --features x11,a11y"
    # R-g-close-6: these two did not build together until `agent` turned
    # the widgets' `observe` on.
    "fulgurite-winit|--features agent,a11y"
    "fulgurite-winit|$N --features x11,gpu-vulkan"
    "fulgurite-winit|$N --features wayland,gpu-gles"
    "fulgurite-winit|--all-features"
    "fulgurite-wgpu|$N --features vulkan"
    "fulgurite-wgpu|$N --features gles"
    # No back end at all: it must still compile (it finds no adapter).
    "fulgurite-wgpu|$N"
)

fail=0
for s in "${SETS[@]}"; do
    pkg=${s%%|*}; args=${s#*|}
    # shellcheck disable=SC2086
    if cargo clippy -q -p "$pkg" $args --all-targets -- -D warnings; then
        echo "backends: clippy ok: $pkg [$args]"
    else
        echo "backends: FAIL -- clippy: $pkg [$args]" >&2; fail=1
    fi
done

for w in x11 wayland; do
    if out=$(cargo test -q -p fulgurite-winit $N --features "$w" 2>&1); then
        n=$(grep -E '^test result: ok' <<<"$out" | awk '{s += $4} END {print s + 0}')
        echo "backends: fulgurite-winit [$N --features $w]: $n tests passed (bound above 0)"
        [ "$n" -gt 0 ] || { echo "backends: FAIL -- the $w-only set ran no test" >&2; fail=1; }
    else
        echo "$out" | tail -20
        echo "backends: FAIL -- tests: fulgurite-winit [$N --features $w]" >&2; fail=1
    fi
done

# A GPU crate with no back end answers "no adapter" and does not panic
# (wgpu's own constructor panics there). The line is required: in a build
# that HAS a back end the test returns early and proves nothing.
out=$(cargo test -q -p fulgurite-wgpu $N --test no_backend -- --nocapture 2>&1)
rc=$?
line=$(grep -m1 '^no_backend: no back end for this platform' <<<"$out" || true)
if [ "$rc" -eq 0 ] && [ -n "$line" ]; then
    echo "backends: fulgurite-wgpu [$N]: $line"
else
    echo "$out" | tail -12
    echo "backends: FAIL -- fulgurite-wgpu [$N]: a build with no back end must answer no adapter (exit $rc; the line that says it ran: '${line:-absent}')" >&2; fail=1
fi

# needed BIN -> the DT_NEEDED names, one a line
needed() { readelf -d "$1" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p'; }
mkdir -p target/backends
for w in x11 wayland; do
    cargo build --release -q -p minimal $N --features "$w" || { echo "backends: FAIL -- minimal [$N --features $w] did not link" >&2; fail=1; continue; }
    cp target/release/minimal "target/backends/minimal-$w"
    libs=$(needed "target/backends/minimal-$w")
    nx=$(grep -cE '^lib(X11|xcb)' <<<"$libs" || true)
    nw=$(grep -cE '^libwayland' <<<"$libs" || true)
    text=$(size -A "target/backends/minimal-$w" | awk '$1 == ".text" {print $2}')
    if [ "$w" = x11 ]; then want="X11 above 0, Wayland 0"; [ "$nx" -gt 0 ] && [ "$nw" -eq 0 ]; else want="Wayland above 0, X11 0"; [ "$nw" -gt 0 ] && [ "$nx" -eq 0 ]; fi \
        || { echo "backends: FAIL -- minimal [$w]: links $nx X11 libraries and $nw Wayland libraries; want $want" >&2; fail=1; }
    echo "backends: minimal [$N --features $w]: links $nx X11 libraries, $nw Wayland libraries (want $want); .text $text B"
done

# Asked twice at most: cargo stops starting jobs at the first failure, and
# on a cold cache softbuffer can fail while the build script is still being
# compiled. The second run finds it built and runs it at once.
for attempt in 1 2; do
    out=$(cargo check -q -p fulgurite-winit $N 2>&1) && {
        echo "backends: FAIL -- fulgurite-winit with NO back end built on this target; it must be refused" >&2; fail=1; }
    grep -q 'fulgurite-winit: no windowing back end is enabled' <<<"$out" && break
done
if grep -q 'fulgurite-winit: no windowing back end is enabled' <<<"$out"; then
    echo "backends: no back end: refused, by name ($(grep -m1 'no windowing back end' <<<"$out" | sed 's/^ *//'))"
else
    echo "backends: FAIL -- a build with no back end failed without naming the features to enable; its first error:" >&2
    grep -m1 -A3 '^error' <<<"$out" | sed 's/^/    /' >&2
    fail=1
fi
exit "$fail"
