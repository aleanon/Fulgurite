#!/usr/bin/env bash
# Every library under crates/, tested ALONE (M43/T43.6,
# docs/plan-gate-hygiene.md §2.3).
#
# `cargo test --workspace` unifies features across the whole selection, so
# a crate whose manifest forgets a feature its tests need still passes
# there, because some neighbour turns the feature on. That is how
# `fulgurite-agent`'s tests passed while `cargo test -p
# fulgurite-agent` failed 19 of them (R13-F7): core's dev-dependency
# enabled the widgets' `observe`, and the agent's own manifest did not.
#
# Only crates/*: those are the published libraries, whose manifests someone
# else will build alone. Examples and fixtures are only ever built by this
# workspace (plan §2.3 weighs the cost).
#
#   scripts/test_crates.sh            every crate
#   scripts/test_crates.sh NAME...    just those
#
# Prints `crate: P passed, F failed` per crate (doctests included) and a
# total, and exits non-zero if any crate failed or did not build.
#
# **Under the requirements the other steps set** (M95/T95.15,
# R-i-gates-6): FULGURITE_REQUIRE_GPU and FULGURITE_REQUIRE_FONTS, through
# scripts/requirement.sh, so an accepted skip is recorded. Without them a
# test that needs an adapter or a system face returned early and counted
# as passed: with every adapter hidden fulgurite-wgpu read 67 passed, and
# with /usr/share/fonts hidden fulgurite-widgets' `append_matches_full_parse`
# passed. No FULGURITE_REQUIRE_DISPLAY: the one test that reads it,
# fulgurite-winit's agent_transport, has `required-features = ["agent"]`
# and is not built alone; dev-shape runs it under the requirement.
#
# **And each crate's zero-test binaries, alone** (M95/T95.19,
# R-i-gates-6's second half, the owner's Q9): after a crate's tests,
# `check_test_counts.sh --alone CRATE` lists every test binary it built
# with `--list`, and a binary listing zero tests must be in
# scripts/zero-tests-alone.allow with its reason (a `#![cfg(feature)]` the
# default build leaves off), or the crate is red; an entry whose binary
# lists tests alone, or that the crate does not build alone, is stale and
# red too. T95.15 had left this unjudged: fulgurite-shell built alone
# listed 25 of 191 binaries empty, and nothing said so.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

FULGURITE_REQUIRE_GPU=$(./scripts/requirement.sh test-crates "fulgurite-wgpu's tests that need an adapter") || exit $?
FULGURITE_REQUIRE_FONTS=$(./scripts/requirement.sh test-crates "the system-face tests") || exit $?
export FULGURITE_REQUIRE_GPU FULGURITE_REQUIRE_FONTS

if [ "$#" -gt 0 ]; then
    crates=("$@")
else
    mapfile -t crates < <(for d in crates/*/; do basename "$d"; done)
fi

t0=$(date +%s)
tp=0; tf=0; bad=0
log=$(mktemp); trap 'rm -f "$log"' EXIT
for c in "${crates[@]}"; do
    s=$(date +%s)
    # R-g-close-80 (docs/results-gpu.md, "NVIDIA's GL is a known limit"):
    # NVIDIA's EGL gives wgpu a GL 3.3 context no GL device can run this
    # renderer on, so where it is installed the one test that asks for GL
    # alone runs under Mesa's EGL, as `just gpu` runs it; without Mesa's
    # EGL beside it the case is not skipped here, and fails as it would.
    nv_egl=/usr/share/glvnd/egl_vendor.d/10_nvidia.json
    mesa_egl=/usr/share/glvnd/egl_vendor.d/50_mesa.json
    gl_case=the_options_choose_the_graphics_api
    if [ "$c" = fulgurite-wgpu ] && [ -f "$nv_egl" ] && [ -f "$mesa_egl" ]; then
        cargo test -p "$c" --no-fail-fast -- --skip "$gl_case" > "$log" 2>&1
        rc=$?
        __EGL_VENDOR_LIBRARY_FILENAMES="$mesa_egl" \
            ./scripts/tests_ran.sh cargo test -p "$c" --test own_device -- --exact "$gl_case" >> "$log" 2>&1 || rc=$?
    else
        cargo test -p "$c" --no-fail-fast > "$log" 2>&1
        rc=$?
    fi
    p=$(grep -oE 'test result: [A-Za-z]+\. [0-9]+ passed; [0-9]+ failed' "$log" \
        | awk '{p += $4; f += $6} END {print p + 0, f + 0}')
    read -r np nf <<< "$p"
    tp=$((tp + np)); tf=$((tf + nf))
    note=""
    if [ "$rc" -ne 0 ] && [ "$nf" -eq 0 ]; then
        note=" -- cargo exited $rc with no failed test (did not build?)"
        grep -m3 -E '^error' "$log" | sed 's/^/    /'
    fi
    # Zero-test binaries alone (Q9): free after the tests above, which
    # built the same selection.
    zc=$(./scripts/check_test_counts.sh --alone "$c" 2>"$log.zero" | grep '^zero-test binaries:')
    zrc=${PIPESTATUS[0]}
    if [ "$zrc" -ne 0 ]; then
        note="$note -- ${zc:-no zero-test count}"
        grep '^test-counts:' "$log.zero" | sed 's/^/    /'
        rc=1
    fi
    rm -f "$log.zero"
    [ "$rc" -ne 0 ] && bad=$((bad + 1))
    echo "$c: $np passed, $nf failed, ${zc#zero-test binaries: }$note ($(( $(date +%s) - s )) s)"
    if [ "$nf" -gt 0 ]; then
        grep -E '^    [a-z_0-9:]+$|^test .* FAILED$' "$log" | head -5 | sed 's/^/    /'
    fi
done
echo "test-crates: ${#crates[@]} crates alone -- $tp passed, $tf failed, $bad crate(s) red ($(( $(date +%s) - t0 )) s)"
[ "$bad" -eq 0 ]
