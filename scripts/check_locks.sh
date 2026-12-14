#!/usr/bin/env bash
# Every workspace's Cargo.lock matches its manifests (M43/T43.12).
#
# `benches-competitive/Cargo.lock` did not match its manifests from M30 to
# M43 (R17-F12): `cargo metadata --locked` there exited 101, and `--locked`
# appeared nowhere in the justfile, ci.yml or the scripts -- so every
# recipe that built there silently rewrote the committed lock, and since
# M35/T35.0 `just test` did too (through check_observe_inlining.sh). A
# gate that edits the tree it is judging proves the working tree, not the
# commit (docs/plan-gate-hygiene.md §0 rule 5).
#
# `cargo metadata --locked --offline` resolves without touching the network
# and refuses to write the lock; a stale lock is an error naming the
# workspace. No compile, so it lives in `just static`.
#
# **Offline needs the index cached.** On a machine that has never fetched
# a crate -- a hosted runner, found by running ci.yml's steps in a clean
# ubuntu:24.04 (docs/results-ci-time.md, "Tier 1") -- it answered "no
# matching package named `serde`" and called a good lock stale. So a
# failed offline resolve is asked again online, still `--locked`: that
# may fetch the index but never writes the lock, and only its failure is
# a stale lock.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

status=0
out=""
# The two under `foreign/` since M92/T92.1, and GPUI's since M102/T102.17:
# they are the pin on every competitor's version, and `competitors.sh`
# builds them `--locked`. Resolving needs no compiler, so GPUI's own
# toolchain (`foreign/gpui/rust-toolchain.toml`) does not matter here.
for ws in . benches-competitive benches-competitive/foreign benches-competitive/foreign/apps benches-competitive/foreign/gpui; do
    if err=$(cargo metadata --locked --offline --format-version 1 --manifest-path "$ws/Cargo.toml" 2>&1 >/dev/null); then
        out="$out${out:+ ; }lock ok: $ws"
    elif err=$(cargo metadata --locked --format-version 1 --manifest-path "$ws/Cargo.toml" 2>&1 >/dev/null); then
        out="$out${out:+ ; }lock ok: $ws (the index fetched: nothing cached offline)"
    else
        echo "lock STALE: $ws -- $ws/Cargo.lock does not match its manifests:" >&2
        echo "$err" | head -4 | sed 's/^/    /' >&2
        echo "    fix: (cd $ws && cargo metadata --offline >/dev/null), review the diff, commit it" >&2
        status=1
    fi
done
# **And the sources, for what runs after this in `just static`.** Its
# crate-graph checks (check_shell_headless, check_default_crates,
# check_tray_cost) read `cargo tree --offline`, which needs every crate's
# manifest on disk; a fresh runner had none and check_tray_cost failed
# "cargo tree failed for features 'tray'". `cargo fetch --locked` writes
# nothing in the tree; offline first, so a warm machine stays offline.
if [ "$status" -eq 0 ] && ! cargo fetch --locked --offline -q 2>/dev/null; then
    if cargo fetch --locked -q; then
        out="$out ; sources fetched (none cached)"
    else
        echo "lock: cargo fetch --locked failed -- the crate graph checks after this cannot run offline" >&2
        status=1
    fi
fi
[ "$status" -eq 0 ] && echo "$out"
exit "$status"
