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

verdict() { # LOG RC
    local line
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
    bad=0
    for c in panic:1:1 fallback:1:77 none:1:77 drive-fail:3:3 panic:0:1; do
        IFS=: read -r name rc want <<<"$c"
        out=$(verdict "$d/$name.log" "$rc"); got=$?
        if [ "$got" = "$want" ]; then
            echo "gpu-skip selftest: $name (rc $rc) -> $got, want $want: ok -- $out"
        else
            echo "gpu-skip selftest: $name (rc $rc) -> $got, want $want: WRONG -- $out"; bad=$((bad + 1))
        fi
    done
    echo "gpu-skip selftest: 5 canned logs, $bad wrong (bound 0)"
    [ "$bad" -eq 0 ]
    exit
fi

[ "$#" -eq 2 ] || { echo "usage: gpu_skip.sh LOG RC | --selftest" >&2; exit 2; }
verdict "$1" "$2"
