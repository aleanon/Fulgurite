#!/usr/bin/env bash
# `just cross-check` -- the platforms nothing here can run, type-checked
# (M92/T92.24: R-g-deps-5, R-g-desk-12, R-g-feat-7, R-g-mob-7;
# docs/plan-goal-fixes-d06e7bec.md). In `check-extra`, so in `just ci`.
#
#   scripts/cross_check.sh                 every target in TARGETS
#   scripts/cross_check.sh <triple>...     those (`just mobile-check`
#                                          names the two phones)
#
# WHAT IT PROVES, AND WHAT IT DOES NOT. `cargo check` type-checks and
# links nothing, so it needs a target's `std` and no linker, SDK or NDK.
# A row that passes says every `cfg` arm of that configuration COMPILES
# for that target: `cfg(windows)`, `cfg(target_os = "macos")`, the
# clipboard's non-Linux arms, the keys' `Os::MacOs`. Before this, no
# recipe compiled any of them, and a `compile_error!` under
# `#[cfg(windows)]` left the whole gate green. It does not say a window
# opens, or that anything runs: no Windows, Apple or Android binary is
# linked or started here.
#
# THE ROWS. For each target: the core, the widgets and the shell; then
# the window crate with no optional feature, with its defaults, with
# EVERY feature of its manifest taken alone, and with all of them. The
# feature list is read from the manifest (`cargo metadata`), so a feature
# added later has a row on every target without anyone remembering to
# add it. The count is printed, and a manifest that yields fewer than
# FEATURE_FLOOR features is a failure of this script, not a short pass.
#
# Android needs one of winit's activity features to build at all (which
# one is the application's choice), so its window-crate rows name
# `winit/android-native-activity`.
#
# A SKIP IS NOT A PASS. A row fails when cargo fails. One kind of failure
# is not a type error: a dependency's BUILD SCRIPT that cannot run for the
# target (it wants a C compiler or an SDK this machine lacks). Such a row
# is a skip: the script exits 77 unless the row is listed by name, with
# its reason, in scripts/cross-check.allow. The unit is the crate
# configuration, never the target: a target is not excused because one
# row of it cannot build. An allow-list entry whose row now passes, or no
# longer exists, is stale and fails.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

# One Windows target, one Apple desktop target, and the two phones. All
# four are declared in rust-toolchain.toml, which
# scripts/check_toolchain_targets.sh holds this file to.
TARGETS=(x86_64-pc-windows-msvc aarch64-apple-darwin aarch64-apple-ios aarch64-linux-android)
FULL=1
[ $# -gt 0 ] && { TARGETS=("$@"); FULL=0; }
ALLOW=scripts/cross-check.allow
FEATURE_FLOOR=20

mapfile -t FEATURES < <(cargo metadata --no-deps --format-version 1 --offline 2>/dev/null | python3 -c '
import json, sys
m = json.load(sys.stdin)
p = next(p for p in m["packages"] if p["name"] == "fulgurite-winit")
print("\n".join(sorted(f for f in p["features"] if f != "default")))')
if [ "${#FEATURES[@]}" -lt "$FEATURE_FLOOR" ]; then
    echo "cross-check: FAIL -- read ${#FEATURES[@]} features of fulgurite-winit from cargo metadata, floor $FEATURE_FLOOR: the rows would not cover the manifest" >&2
    exit 1
fi

# allowed KEY -> 0 when a line `KEY: <reason>` is in the allow list
allowed() {
    local l
    [ -f "$ALLOW" ] || return 1
    while IFS= read -r l; do
        [[ "$l" == "$1: "?* ]] && return 0
    done < "$ALLOW"
    return 1
}

log=$(mktemp); trap 'rm -f "$log"' EXIT
rows=0; ok=0; bad=0; skipped=0; excused=0
declare -A SEEN_ALLOWED=()

# check TARGET NAME CARGO-ARGS...
check() {
    local target=$1 name=$2 rc first key
    shift 2
    key="$target: $name"
    rows=$((rows + 1))
    cargo check -q --target "$target" "$@" >"$log" 2>&1
    rc=$?
    if [ "$rc" -eq 0 ]; then
        ok=$((ok + 1))
        echo "cross-check: $key: ok"
        if allowed "$key"; then
            echo "cross-check: FAIL -- '$key' is in $ALLOW and it builds: the entry is stale" >&2
            bad=$((bad + 1))
        fi
        return
    fi
    first=$(grep -m1 -E '^error' "$log" | cut -c1-160)
    if grep -qE '^error: failed to run custom build command for' "$log"; then
        if allowed "$key"; then
            excused=$((excused + 1)); SEEN_ALLOWED["$key"]=1
            echo "cross-check: $key: skip, allowed ($ALLOW) -- ${first:-a build script failed}"
        else
            skipped=$((skipped + 1))
            echo "cross-check: $key: SKIP(77) -- a build script cannot run for this target, and the row is not in $ALLOW: ${first:-see cargo}" >&2
        fi
        return
    fi
    bad=$((bad + 1))
    echo "cross-check: $key: FAILED (exit $rc): ${first:-see cargo}" >&2
    grep -E '^(error|  *-->)' "$log" | sed -n '2,6p' | sed 's/^/    /' >&2
}

for t in "${TARGETS[@]}"; do
    # Android: winit refuses to build without an activity feature.
    act=""; case "$t" in *-linux-android*) act="winit/android-native-activity";; esac
    with() { local f=$1; [ -n "$act" ] && f=${f:+$f,}$act; printf '%s' "$f"; }
    check "$t" "fulgurite" -p fulgurite
    check "$t" "fulgurite-widgets" -p fulgurite-widgets
    check "$t" "fulgurite-shell" -p fulgurite-shell
    # M92/T92.41: the device canvas is `no_std` and names no platform, so
    # it must build wherever the core does, with every feature.
    check "$t" "fulgurite-device, all features" -p fulgurite-device --all-features
    f=$(with "")
    check "$t" "fulgurite-winit, no default features" -p fulgurite-winit --no-default-features ${f:+--features "$f"}
    check "$t" "fulgurite-winit, default features" -p fulgurite-winit ${f:+--features "$f"}
    for feat in "${FEATURES[@]}"; do
        check "$t" "fulgurite-winit + $feat" -p fulgurite-winit --features "$(with "$feat")"
    done
    check "$t" "fulgurite-winit, all features" -p fulgurite-winit --all-features ${act:+--features "$act"}
done

# An allow-list entry no row used is stale: its row passed (reported
# above), or was renamed. Only a full run can say so: a run of some
# targets has not tried the others' rows.
if [ -f "$ALLOW" ] && [ "$FULL" = 1 ]; then
    while IFS= read -r line; do
        case "$line" in ''|'#'*) continue;; esac
        used=0
        for key in "${!SEEN_ALLOWED[@]}"; do [[ "$line" == "$key: "?* ]] && used=1; done
        [ "$used" = 1 ] || { echo "cross-check: FAIL -- $ALLOW lists '$line' and no row of this run skipped under that name: the entry is stale" >&2; bad=$((bad + 1)); }
    done < "$ALLOW"
fi

echo "cross-check: ${#TARGETS[@]} targets (${TARGETS[*]}), ${#FEATURES[@]} window-crate features each taken alone (floor $FEATURE_FLOOR): $rows rows -- $ok ok, $bad failed (bound 0), $skipped skipped and not allowed (bound 0), $excused skipped and allowed"
[ "$bad" -eq 0 ] || exit 1
[ "$skipped" -eq 0 ] || exit 77
exit 0
