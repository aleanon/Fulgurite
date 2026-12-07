#!/usr/bin/env bash
# `just shell-debug-assertions`: the shell's tests with its debug
# assertions ON -- M92/T92.25 (R-g-deps-6, R-g-feat-5).
#
# The root manifest's `[profile.dev.package.fulgurite-shell]` sets
# `opt-level = 3` and `debug-assertions = false`, because an unoptimised
# rasteriser makes a debug window unusable (docs/results-frame-cost.md, "A
# consumer's dev build"). Cargo reads profiles from the top-level
# workspace only, so **no consumer gets those lines**: an application's
# `cargo run` and `cargo test` build the shell with debug assertions on.
# Every `debug_assert!`, every overflow check and every std `ub_checks`
# precondition in the rasteriser is live there, and until this leg nothing
# in this repository had ever run with them.
#
# So this runs the shell's suite once as a consumer's manifest builds it:
# the three keys of the workspace's override put back to Cargo's dev
# defaults (`debug-assertions = true` and `opt-level = 0` for the shell,
# `opt-level = 0` for fontdue).
#
# **The setup is asserted, by a test that must have run.** A profile key
# given to `--config` that cargo does not know is ignored without a word,
# and the suite would then pass as it does everywhere else. So
# `tests/debug_assertions.rs` reads the shell's own
# `DEBUG_ASSERTIONS` and requires it true under
# FULGURITE_EXPECT_SHELL_DEBUG_ASSERTIONS=1, and this script requires that
# test's PASS line in the output and prints the count of tests beside it.
#
# **One binary is excluded, by name, and printed**: `damage_covers`
# (M99/T99.0) renders the whole window twice per step over the catalogue,
# every `.lss` property and every event at scales 1 and 2, and through an
# unoptimised rasteriser its scale-2 chunks pass nextest's 240 s hang
# ceiling (five did, 2026-12-07). Its contract is about the journal, not
# about an assertion in the rasteriser, and it runs in `dev-shape` under
# the same features with the shell as the workspace builds it.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

command -v cargo-nextest >/dev/null || { echo "shell-debug-assertions: FAIL -- cargo-nextest is a prerequisite (see \`just dev-shape\`)" >&2; exit 1; }
FEATURES=fonts,shaping,agent,reload,a11y
# One key per word. SHELL_DEBUG_ASSERTIONS_CONFIG replaces them, for the
# selftest plant that misspells one.
read -r -a KEYS <<<"${SHELL_DEBUG_ASSERTIONS_CONFIG:-profile.dev.package.fulgurite-shell.debug-assertions=true profile.dev.package.fulgurite-shell.opt-level=0 profile.dev.package.fontdue.opt-level=0}"
CONFIG=(); for k in "${KEYS[@]}"; do CONFIG+=(--config "$k"); done
log=$(mktemp); trap 'rm -f "$log"' EXIT
EXCLUDED=damage_covers
echo "shell-debug-assertions: excluded binary $EXCLUDED (whole-window renders per step at opt-level 0 pass the 240 s hang ceiling; it runs in dev-shape)"

FULGURITE_EXPECT_SHELL_DEBUG_ASSERTIONS=1 \
FULGURITE_REQUIRE_FONTS=$(./scripts/requirement.sh shell-debug-assertions "the system-face tests") \
    cargo nextest run -p fulgurite-shell --features "$FEATURES" --no-fail-fast "${CONFIG[@]}" -E "not binary($EXCLUDED)" >"$log" 2>&1
rc=$?
setup=$(grep -cE 'PASS .*fulgurite-shell::debug_assertions the_shell_is_built_with_the_debug_assertions_the_run_asked_for' "$log" || true)
summary=$(grep -E '^\s*Summary ' "$log" | tail -1 | sed 's/^ *//')
echo "shell-debug-assertions: fulgurite-shell [--features $FEATURES] with ${CONFIG[*]}: ${summary:-no summary line}; the setup test passed $setup time(s) (bound 1)"
if [ "$rc" -ne 0 ] || [ "$setup" -ne 1 ]; then
    grep -E '^\s*(FAIL|SIGABRT|SIGSEGV|TIMEOUT|LEAK)' "$log" | sort -u | head -40 >&2
    [ "$setup" -eq 1 ] || echo "shell-debug-assertions: FAIL -- the test that reads the shell's own DEBUG_ASSERTIONS did not pass: the assertions were not on, so this run tested nothing it claims to" >&2
    [ "$rc" -eq 0 ] || { echo "shell-debug-assertions: FAIL -- cargo nextest exited $rc; its output ends:" >&2; tail -30 "$log" >&2; }
    exit 1
fi
echo "shell-debug-assertions: ok"
