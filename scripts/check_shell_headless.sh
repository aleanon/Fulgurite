#!/usr/bin/env bash
# M83/T83.0 (docs/plan-gpu-extension.md): fulgurite-shell names no
# window and no GPU. D1(b) moves `Backend` and `Frame` into the shell
# (T83.1) on the premise that the shell can hold the trait without
# pulling in what implements it -- winit, softbuffer, wgpu. Nothing
# failed to compile if that premise broke: a dependency edge is
# invisible until someone counts it, so this counts it.
#
# Three builds: the default (`default = []`), `--features session` and
# `--features truetype`. T83.1's `backend` module lives behind `session`
# (behind `truetype` until M92/T92.16 split that in two).
#
# **And the `session` build names no font library** (M92/T92.16,
# docs/seams-decision.md §5): a session measures and a backend draws
# through the fonts object, so the half of the shell a consumer's own
# renderer and face need must hold no fontdue and no ttf-parser. That is
# an edge too, as invisible as the others until it is counted.
#
# Each is read with
# `cargo tree -e normal --locked --offline` and its unique-crate count
# printed the way K2 counts (`--prefix none`, `(*)` stripped, `sort -u`;
# docs/plan-iced-roadmap.md K2). A crate of the winit, softbuffer or wgpu
# families in either build fails by name. A `cargo tree` that itself
# fails -- a stale lock under `--locked`, a crate not in the offline
# cache -- is reported as that, never as a pass, with cargo's stderr.
# Only cargo's STDOUT is counted: "Blocking waiting for file lock on
# package cache" arrives on stderr whenever another cargo process holds
# the lock, and counted as a crate it made 17 read 18 with nothing
# changed.
#
# No compile: `cargo tree` reads the lock and the manifests only, so this
# runs in `just static` before anything builds.
set -uo pipefail
cd "$(dirname "$0")/.."
export LC_ALL=C

FORBIDDEN='^(winit|softbuffer|wgpu)(-[a-z0-9-]+)? v'
fail=0
err=$(mktemp) || exit 1
trap 'rm -f "$err"' EXIT

FONTS='^(fontdue|ttf-parser|rustybuzz) v'
for build in default session truetype; do
    args=(-p fulgurite-shell -e normal --locked --offline --prefix none)
    [ "$build" = default ] || args+=(--features "$build")
    if ! out=$(cargo tree "${args[@]}" 2>"$err"); then
        echo "check_shell_headless: cargo tree failed for the $build build -- not a pass:" >&2
        tail -5 "$err" >&2
        exit 1
    fi
    if [ -z "$out" ]; then
        echo "check_shell_headless: cargo tree printed no crates for the $build build -- not a pass" >&2
        exit 1
    fi
    crates=$(printf '%s\n' "$out" | sed 's/ (\*)$//' | sort -u)
    n=$(printf '%s\n' "$crates" | grep -c .)
    bad=$(printf '%s\n' "$crates" | grep -E "$FORBIDDEN" | sed 's/ (.*$//' | tr '\n' ' ')
    if [ "$build" != truetype ]; then
        fonts=$(printf '%s\n' "$crates" | grep -E "$FONTS" | sed 's/ (.*$//' | tr '\n' ' ')
        if [ -n "$fonts" ]; then
            echo "check_shell_headless: the shell's $build build depends on ${fonts% } -- the text-paint seam (M92/T92.16) needs a session and a backend with no font library" >&2
            fail=1
        fi
    fi
    if [ -n "$bad" ]; then
        echo "check_shell_headless: the shell's $build build depends on ${bad% } -- the backend seam (D1 b) needs a shell with no window or GPU crate" >&2
        fail=1
    else
        echo "check_shell_headless: $build build, $n crates, none of winit/softbuffer/wgpu"
    fi
done

exit $fail
