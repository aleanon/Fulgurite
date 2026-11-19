#!/usr/bin/env bash
# `just backends`: every single back-end set of the window crate and of
# the GPU crate builds, lints and (where it has tests) passes them --
# M92/T92.20, T92.21 and T92.22 (docs/plan-goal-fixes-d06e7bec.md). In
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
#      set, and on the GPU-only set, which has no software presenter
#      (they open no window);
#   3. `examples/minimal` linked in release for X11 only and for Wayland
#      only WITHOUT the dlopen features, so the system libraries are
#      linked rather than loaded -- the one configuration a `cargo check`
#      cannot prove -- and each binary's dynamic section is read: the X11
#      build needs libX11 and no libwayland, the Wayland build the
#      reverse;
#   3b. T92.22: `examples/minimal` linked for the GPU alone
#      (`x11,gpu-vulkan`, no `software`): it holds 0 softbuffer symbols,
#      where the X11 software build of step 3 holds some (the positive
#      control), and it holds the GPU backend's, where that build holds
#      none. So each single-backend build is that build;
#   4. the GPU crate with no back end: it answers "no adapter", where
#      wgpu's own constructor panics;
#   5. the refusal: a Linux build with NO back end fails, and says which
#      features to name (the window crate's build script). Without that
#      message the failure is E0392 inside a softbuffer macro.
#
# Running a window on each set is `just live`'s live-gate-x11 and
# live-gate-wayland legs (scripts/live_gate.sh --windowing), and its
# present-rate leg for the two single-backend builds (T92.22).
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

N=--no-default-features
SETS=(
    "fulgurite-winit|$N --features x11,software"
    "fulgurite-winit|$N --features wayland,software"
    "fulgurite-winit|$N --features x11,x11-dlopen,wayland,wayland-dlopen,wayland-csd-adwaita,kms,clipboard"
    "fulgurite-winit|$N --features x11,software,a11y"
    # T92.22: no backend of the crate's own at all. It compiles, by
    # decision: a program's own backend can be the only one.
    "fulgurite-winit|$N --features x11"
    # R-g-close-6: these two did not build together while the widgets
    # gated on a feature of their own (closed for good by M92/T92.23).
    "fulgurite-winit|--features agent,a11y"
    # The two below have no `software`: the GPU alone, no softbuffer.
    "fulgurite-winit|$N --features x11,gpu-vulkan"
    "fulgurite-winit|$N --features wayland,gpu-gles"
    # Both: the GPU with the software fallback, on one display server.
    "fulgurite-winit|$N --features x11,software,gpu-vulkan"
    "fulgurite-winit|--all-features"
    # T92.24 (R-g-feat-7): the file pickers, on their own. `--all-features`
    # above compiles the arms under the feature (a type error planted
    # there fails that row); this is the feature without the others. The
    # window crate WITHOUT the clipboard is every `$N` row that does not
    # name it, the first two included.
    "fulgurite-winit|--features dialogs"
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

for w in x11,software wayland,software x11,gpu-vulkan; do
    if out=$(cargo test -q -p fulgurite-winit $N --features "$w" 2>&1); then
        n=$(grep -E '^test result: ok' <<<"$out" | awk '{s += $4} END {print s + 0}')
        echo "backends: fulgurite-winit [$N --features $w]: $n tests passed (bound above 0)"
        [ "$n" -gt 0 ] || { echo "backends: FAIL -- the [$w] set ran no test" >&2; fail=1; }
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
    cargo build --release -q -p minimal $N --features "$w,software" || { echo "backends: FAIL -- minimal [$N --features $w,software] did not link" >&2; fail=1; continue; }
    cp target/release/minimal "target/backends/minimal-$w"
    libs=$(needed "target/backends/minimal-$w")
    nx=$(grep -cE '^lib(X11|xcb)' <<<"$libs" || true)
    nw=$(grep -cE '^libwayland' <<<"$libs" || true)
    text=$(size -A "target/backends/minimal-$w" | awk '$1 == ".text" {print $2}')
    if [ "$w" = x11 ]; then want="X11 above 0, Wayland 0"; [ "$nx" -gt 0 ] && [ "$nw" -eq 0 ]; else want="Wayland above 0, X11 0"; [ "$nw" -gt 0 ] && [ "$nx" -eq 0 ]; fi \
        || { echo "backends: FAIL -- minimal [$w]: links $nx X11 libraries and $nw Wayland libraries; want $want" >&2; fail=1; }
    echo "backends: minimal [$N --features $w,software]: links $nx X11 libraries, $nw Wayland libraries (want $want); .text $text B"
done

# T92.22: the GPU-only build is that build. Symbols, because softbuffer
# loads nothing of its own that a dynamic section would name.
sym() { nm -C "$1" 2>/dev/null | grep -cE "$2" || true; }
if cargo build --release -q -p minimal $N --features x11,gpu-vulkan; then
    cp target/release/minimal target/backends/minimal-gpu-only
    g_soft=$(sym target/backends/minimal-gpu-only '(^|[ <(&*,])softbuffer::')
    s_soft=$(sym target/backends/minimal-x11 '(^|[ <(&*,])softbuffer::')
    g_gpu=$(sym target/backends/minimal-gpu-only 'fulgurite_wgpu::')
    s_gpu=$(sym target/backends/minimal-x11 'fulgurite_wgpu::')
    text=$(size -A target/backends/minimal-gpu-only | awk '$1 == ".text" {print $2}')
    echo "backends: minimal [$N --features x11,gpu-vulkan]: softbuffer:: symbols $g_soft / bound 0 (the X11 software build: $s_soft, must not be 0); fulgurite_wgpu:: symbols $g_gpu, must not be 0 (the X11 software build: $s_gpu / bound 0); .text $text B"
    [ "$g_soft" -eq 0 ] && [ "$s_soft" -gt 0 ] && [ "$g_gpu" -gt 0 ] && [ "$s_gpu" -eq 0 ] \
        || { echo "backends: FAIL -- the two single-backend builds of minimal are not each one backend (the line above)" >&2; fail=1; }
else
    echo "backends: FAIL -- minimal [$N --features x11,gpu-vulkan] did not link" >&2; fail=1
fi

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
