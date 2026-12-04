#!/usr/bin/env bash
# gpu_skip.sh LOG RC -- the verdict on a GPU leg that did not pass
# (M95/T95.15, R-i-gates-4).
#
# A GPU leg is a SKIP (exit 77) only when its window SAID it had no
# adapter: a line matching NO_ADAPTER below, which the window crate prints
# when no GPU backend started ("no usable GPU adapter -- falling back ..."
# or "... and this binary was built without the `software` feature") or
# when it then had no backend at all ("no backend for the window").
# Anything else is the leg's own exit status, RC (1 when RC is 0).
#
# **Unless the window also said why it had none, and the why is a fault**
# (M96/T96.9, R-j-gpu-5): the window prints the same fallback line when
# GpuBackend::shared answers None for any reason, and two of those reasons
# are this repository's code on a working GPU, not a machine without one:
# the shapes pipeline failing validation ("its pipeline could not be
# made", a WGSL or layout regression) and a surface that could not be made.
# A line matching FAULT below makes the leg a failure whatever else the
# log says. Before T96.9 a shader that did not compile on the RTX 4070 was
# filed "no adapter on this machine -- skipped (77)", and
# FULGURITE_ALLOW_SKIP=1 accepted it. The selftest checks that each FAULT
# phrase is still printed by crates/fulgurite-wgpu, so a reworded message
# cannot quietly turn this back into a skip.
#
# Until T95.15 `shader-drive`'s and `hot-window-drive`'s GPU legs, and
# `gpu-parity`, called a leg a skip when its log LACKED the success line
# (`fulgurite: gpu`). A GPU build that panicked before its backend existed
# lacks it too, and under FULGURITE_ALLOW_SKIP=1 it was recorded as
# "live: 1 live gate(s)" -- a crash filed as an accepted skip. present_rate.sh
# and device_lost.sh already matched the positive line.
#
# `gpu_skip.sh --selftest` judges canned logs both ways (`just static`).
set -uo pipefail
NO_ADAPTER='no usable GPU adapter|no backend for the window'
FAULT='its pipeline could not be made|the surface could not be made'

verdict() { # LOG RC
    local line
    line=$(grep -m1 -E "$FAULT" "$1" 2>/dev/null || true)
    if [ -n "$line" ]; then
        local rc=$2
        [ "$rc" != 0 ] || rc=1
        echo "FAIL (exit $rc) -- the GPU is there and the window's own GPU setup failed (/$FAULT/), which is not \"no adapter\": $line"
        return "$rc"
    fi
    line=$(grep -m1 -E "$NO_ADAPTER" "$1" 2>/dev/null || true)
    if [ -n "$line" ]; then
        echo "no adapter on this machine -- skipped (77): $line"
        return 77
    fi
    local rc=$2
    [ "$rc" != 0 ] || rc=1
    echo "FAIL (exit $rc) -- the GPU leg did not pass and its window never said it had no adapter (/$NO_ADAPTER/): $(grep -v '^[[:space:]]*$' "$1" 2>/dev/null | tail -2 | tr '\n' ' ' | cut -c1-200)"
    return "$rc"
}

if [ "${1:-}" = --selftest ]; then
    d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
    printf "thread 'main' panicked at examples/shader/src/main.rs:297:5:\nINJECTED: a GPU-build window that panics before its backend exists\n" > "$d/panic.log"
    printf 'no usable GPU adapter — falling back to the software canvas\nfulgurite: software (softbuffer)\n' > "$d/fallback.log"
    printf 'fulgurite: no backend for the window (Gpu was asked for): no GPU backend started, and this binary was built without the `software` feature, so there is nothing to fall back to\n' > "$d/none.log"
    printf 'fulgurite: gpu (NVIDIA GeForce RTX 4070), shared context (1 surface)\nshader-drive: FAIL -- plasma absent at the centre\n' > "$d/drive-fail.log"
    # T96.9: the review's log, a WGSL regression on a working GPU, and a
    # surface that could not be made; each is followed by the fallback line.
    printf 'fulgurite: not using NVIDIA GeForce RTX 4070 (Vulkan, DiscreteGpu): its pipeline could not be made: Validation Error\nno usable GPU adapter — falling back to the software canvas\nfulgurite: software (softbuffer)\n' > "$d/pipeline.log"
    printf 'fulgurite: the surface could not be made: no suitable backend\nno usable GPU adapter, and this binary was built without the `software` feature\nfulgurite: no backend for the window (Gpu was asked for): no GPU backend started\n' > "$d/surface.log"
    bad=0
    for c in panic:1:1 fallback:1:77 none:1:77 drive-fail:3:3 panic:0:1 pipeline:1:1 pipeline:0:1 surface:1:1; do
        IFS=: read -r name rc want <<<"$c"
        out=$(verdict "$d/$name.log" "$rc"); got=$?
        if [ "$got" = "$want" ]; then
            echo "gpu-skip selftest: $name (rc $rc) -> $got, want $want: ok -- $out"
        else
            echo "gpu-skip selftest: $name (rc $rc) -> $got, want $want: WRONG -- $out"; bad=$((bad + 1))
        fi
    done
    # Positive control: every FAULT phrase is still what the GPU crate prints.
    here=$(cd "$(dirname "$0")/.." && pwd)
    IFS='|' read -r -a phrases <<<"$FAULT"
    for p in "${phrases[@]}"; do
        if grep -qF -- "$p" "$here/crates/fulgurite-wgpu/src/lib.rs"; then
            echo "gpu-skip selftest: FAULT phrase '$p' is printed by crates/fulgurite-wgpu: ok"
        else
            echo "gpu-skip selftest: FAULT phrase '$p' is printed by nothing in crates/fulgurite-wgpu: WRONG -- it can never match"
            bad=$((bad + 1))
        fi
    done
    # The sibling sweep (M96/T96.9's, R-j-close-1): no other script judges
    # a GPU leg by the no-adapter words itself. One that does skips on a
    # pipeline failure, which is the defect T96.9 fixed here. A line that
    # reads the words for another reason is listed in SWEEP_ALLOW with it.
    SWEEP_ALLOW='scripts/present_rate.sh:present-rate-refusal.log'  # the refusal leg WANTS the line: a GPU-only build asked for the software canvas must say why
    sweep=$(cd "$here" && git ls-files -co --exclude-standard scripts \
        | grep -vE '^scripts/(gpu_skip\.sh|selftest/plants/)' \
        | xargs grep -nE "$NO_ADAPTER" 2>/dev/null || true)
    nsib=0
    while IFS= read -r hit; do
        [ -n "$hit" ] || continue
        f=${hit%%:*}
        ok=0
        for a in $SWEEP_ALLOW; do
            [ "$f" = "${a%%:*}" ] && [[ $hit == *"${a#*:}"* ]] && ok=1
        done
        [ "$ok" = 1 ] && continue
        echo "gpu-skip selftest: $hit -- judges a GPU leg by the no-adapter words itself: WRONG, ask scripts/gpu_skip.sh"
        nsib=$((nsib + 1))
    done <<<"$sweep"
    bad=$((bad + nsib))
    echo "gpu-skip selftest: 8 canned verdicts, ${#phrases[@]} phrases and a sweep of scripts/ ($nsib reading the words themselves), $bad wrong (bound 0)"
    [ "$bad" -eq 0 ]
    exit
fi

[ "$#" -eq 2 ] || { echo "usage: gpu_skip.sh LOG RC | --selftest" >&2; exit 2; }
verdict "$1" "$2"
