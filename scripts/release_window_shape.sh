#!/usr/bin/env bash
# `just release-window-shape`: a shipped release window links no panic-
# recovery code, (M81/T81.1, symbols since T81.3) no shaper, and (M82/T82.7)
# no outline code -- M52 (docs/plan-embedded-footprint.md §2.2, F-NEW-3).
#
# M36's rule 3 (docs/plan-panic-recovery.md) says recovery is there in debug
# builds and in release builds with `fulgurite-winit/reload`, and that a
# release build without it keeps the default behaviour. The behaviour was
# right: recovery was off, no hook installed, nothing caught. The LINK was
# not: the window crate chose the policy as a `const` and handed it to a
# runtime field, every guarded arm tested the field, and so every
# `fulgurite_shell::recover::` function -- the failure screen, the
# report, the panic hook -- was compiled into every release window. No gate
# priced a release window binary: fixtures/binsize depends on neither the
# shell nor the window crate.
#
# So this builds `examples/minimal` in release twice and counts the
# `fulgurite_shell::recover::` symbols in each, printed beside `.text`:
#
#   * default features (no `reload`): the count must be 0;
#   * `--features fulgurite-winit/reload`: the count must be ABOVE 0,
#     so the `cfg` is shown switching both ways. A count of 0 there means
#     the pattern matches nothing -- a gate that could not have gone red.
#
# The binary is the one cargo reports having built, as in
# scripts/lib/firmware.sh, so a CARGO_TARGET_DIR cannot leave it judging a
# stale ./target.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

PATTERN='fulgurite_shell::recover::'
# Symbols DEFINED in the recover module: the demangled name begins with
# its path (or `<` and its path, for an impl). Not `core::ptr::drop_in_place
# <Option<fulgurite_shell::recover::PanicReport>>` -- the drop glue of
# `Host`'s always-`None` failure field, 3 x 118 B, which is data every
# host carries under `panic = "unwind"` and not recovery code. Recorded in
# docs/results-embedded.md (M52/T52.7), not hidden: it prints below.
DEFINED_RE='^[0-9a-f]+ [0-9a-f]+ [A-Za-z] <?fulgurite_shell::recover::'

# **Expected red until M52/T52.7**, which makes recovery a type. While this
# is set, the bound-0 check going red is reported and passes, and it going
# GREEN fails -- so the marker cannot outlive the fix it waits for. It
# covers that one check only: a reload build with no recovery symbol is
# red whatever this says.
XFAIL=""

# Build `minimal` in release with extra cargo args; print the executable.
build() {
    cargo build --release -q -p minimal "$@" --message-format=json | python3 -c '
import json, sys
exe = None
for line in sys.stdin:
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if m.get("reason") == "compiler-artifact" and m.get("target", {}).get("name") == "minimal" \
            and m.get("executable"):
        exe = m["executable"]
if not exe:
    sys.exit("release-window-shape: cargo reported no executable for minimal")
print(exe)
'
}

# count BIN -> "<symbols> <bytes> <text>"
count() {
    local syms n bytes text
    syms=$(nm -C --size-sort -S --radix=d "$1") || { echo "release-window-shape: nm failed on $1" >&2; return 1; }
    n=$(printf '%s\n' "$syms" | grep -cE "$DEFINED_RE" || true)
    bytes=$(printf '%s\n' "$syms" | grep -E "$DEFINED_RE" | awk '{s += $2} END {print s + 0}')
    glue=$(printf '%s\n' "$syms" | grep -F "$PATTERN" | grep -vcE "$DEFINED_RE" || true)
    text=$(size -A "$1" | awk '$1 == ".text" {print $2}')
    echo "$n $bytes $text $glue"
}

tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
off=$(build) || exit 1
# Both builds write the same path: keep this one to name its symbols.
cp "$off" "$tmp/minimal-off" && off="$tmp/minimal-off"
read -r n_off b_off t_off g_off <<<"$(count "$off")" || exit 1

# ---- M81/T81.1: no shaper in a default window ---------------------------
#
# docs/plan-shaped-paint.md (D1 a) puts rustybuzz and unicode-bidi behind
# the shell's default-off `shaping` feature (fulgurite-winit/shaping
# forwards it). A default release window links no symbol of either crate.
# Two positive controls. The SYMBOLS (M81/T81.3, when the feature got its
# code): a release `minimal` built with `fulgurite-winit/shaping` links
# more than 0 of them, because the stack's mode is a runtime branch in
# `FontStack::place_run_into` -- so the pattern is shown matching, and the
# default's 0 is a 0 the pattern could have exceeded. And the GRAPH (T81.1,
# when `shaping` held no code and the linker kept 0 either way).
# The graph is compared against `fonts`, not the bare default: `shaping`
# implies `fonts`, so against the default it would count fontdue's
# eight packages and stay above 0 with the text crate dropped from it.
SHAPE_RE='(^|[^A-Za-z0-9_])(rustybuzz|unicode_bidi)::'
n_shape=$(nm -C "$off" | grep -cE "$SHAPE_RE" || true)
echo "release-window-shape: default window: $n_shape rustybuzz::/unicode_bidi:: symbols (bound 0)"
tree_count() {
    cargo tree -p fulgurite-shell -e normal --prefix none "$@" 2>/dev/null \
        | sed 's/ (\*)$//' | sort -u | wc -l
}
shaped_bin=$(build --features fulgurite-winit/shaping) || exit 1
n_shape_on=$(nm -C "$shaped_bin" | grep -cE "$SHAPE_RE" || true)
echo "release-window-shape: window with fulgurite-winit/shaping: $n_shape_on rustybuzz::/unicode_bidi:: symbols (bound > 0)"
g_plain=$(tree_count --features fonts)
g_shape=$(tree_count --features shaping)
echo "release-window-shape: fulgurite-shell graph: $g_plain packages with \`fonts\` (what a window builds), $g_shape with \`shaping\` (difference $((g_shape - g_plain)), bound > 0)"

# ---- M82/T82.7: no outline code in a default window ---------------------
#
# docs/plan-paint-vocabulary.md puts `TextMeasure::outline`'s real answer
# behind the shell's default-off `vector-text` (fulgurite-winit/
# vector-text forwards it). Without it `FontMetrics` keeps the provided
# `false`, whose symbol is the core trait's, so a default release window
# links no symbol of the shell's outline code: `FontStack::outline`, its
# ttf-parser builder `OutlinePen`, the scale-dividing `LogicalPath`, and
# `FontMetrics`'s override. The positive control is a window built with the
# feature, where the override sits in `FontMetrics`'s vtable and so links.
# Not ttf-parser's own symbols: fontdue parses every outline through them
# at load, in every window.
OUTLINE_RE='fulgurite_shell::text::(OutlinePen|LogicalPath|FontStack::outline)|FontMetrics as fulgurite::cx::TextMeasure>::outline'
n_outline=$(nm -C "$off" | grep -cE "$OUTLINE_RE" || true)
outline_bin=$(build --features fulgurite-winit/vector-text) || exit 1
n_outline_on=$(nm -C "$outline_bin" | grep -cE "$OUTLINE_RE" || true)
t_outline_on=$(size -A "$outline_bin" | awk '$1 == ".text" {print $2}')
echo "release-window-shape: default window: $n_outline outline symbols (bound 0), .text $t_off B"
echo "release-window-shape: window with fulgurite-winit/vector-text: $n_outline_on outline symbols (bound > 0), .text $t_outline_on B"
echo "release-window-shape: without reload: $n_off recover symbols ($b_off B) (bound 0), .text $t_off B; $g_off drop-glue symbols naming a recover type (not code; recorded)"


# ---- M92/T92.25: no test hooks in a default window ----------------------
#
# R-g-api-14: every release window read variables that exist for this
# repository's gates, and linked the PPM writer and the stage profiler to
# serve two of them. They are behind the window crate's default-off
# `test-hooks` now (crates/fulgurite-winit/src/hooks.rs). Two halves:
#
#   * SYMBOLS. A default release window links none of the shot path's
#     code; one built with `test-hooks` links more than 0, so the pattern
#     is shown matching.
#   * THE REFUSAL. A build without the feature does not ignore a hook: with
#     any one of them set it exits non-zero and names the variable,
#     before it asks for a display. One run per variable, the others unset
#     whatever this script inherited. And the accepting
#     direction: the `test-hooks` build, handed `FULGURITE_SHOT`, writes
#     the frame and exits 0.
HOOKS_RE='fulgurite_shell::profile::|fulgurite_shell::software::Canvas::to_ppm|fulgurite_winit::hooks::(shot|place|parse_scale)'
# The list is `hooks::VARS`, read from the source (M92/T92.96,
# R-g-close-45): a copy here held six names while a seventh,
# `FULGURITE_FRAME_REPORT`, was read by every window, so the refusal was
# never asked about it. Fewer than seven names read is a parser that
# stopped, and fails.
HOOK_VARS=$(sed -n '/^pub const VARS/,/^];/p' crates/fulgurite-winit/src/hooks.rs | grep -oE '"FULGURITE_[A-Z_]+"' | tr -d '"' | tr '\n' ' ')
n_vars=$(wc -w <<<"$HOOK_VARS")
if [ "$n_vars" -lt 7 ]; then
    echo "release-window-shape: read $n_vars test-hook names from hooks::VARS (want at least 7): $HOOK_VARS" >&2
    exit 1
fi
unset_hooks=(); for v in $HOOK_VARS; do unset_hooks+=(-u "$v"); done
n_hooks=$(nm -C "$off" | grep -cE "$HOOKS_RE" || true)
hooks_bin=$(build --features fulgurite-winit/test-hooks) || exit 1
n_hooks_on=$(nm -C "$hooks_bin" | grep -cE "$HOOKS_RE" || true)
t_hooks_on=$(size -A "$hooks_bin" | awk '$1 == ".text" {print $2}')
env "${unset_hooks[@]}" -u DISPLAY -u WAYLAND_DISPLAY FULGURITE_SHOT="$tmp/on.ppm" "$hooks_bin" >"$tmp/on.log" 2>&1
shot_rc=$?
shot_bytes=$(stat -c %s "$tmp/on.ppm" 2>/dev/null || echo 0)
n_refused=0
not_refused=""
for v in $HOOK_VARS; do
    env "${unset_hooks[@]}" -u DISPLAY -u WAYLAND_DISPLAY "$v=$tmp/off-$v.ppm" "$off" >"$tmp/off-$v.log" 2>&1
    rc=$?
    if [ "$rc" -ne 0 ] && grep -qF "\`$v\` is set" "$tmp/off-$v.log" && [ ! -e "$tmp/off-$v.ppm" ]; then
        n_refused=$((n_refused + 1))
    else
        not_refused="$not_refused $v(exit $rc)"
    fi
done
echo "release-window-shape: default window: $n_hooks test-hook symbols (bound 0), .text $t_off B; with one of the $n_vars hook variables set it refused to start, naming it, $n_refused times of $n_vars (bound $n_vars)"
echo "release-window-shape: window with fulgurite-winit/test-hooks: $n_hooks_on test-hook symbols (bound > 0), .text $t_hooks_on B; FULGURITE_SHOT wrote $shot_bytes B and exited $shot_rc (bound: > 0 B, exit 0)"

on=$(build --features fulgurite-winit/reload) || exit 1
read -r n_on b_on t_on g_on <<<"$(count "$on")" || exit 1
echo "release-window-shape: with reload:    $n_on recover symbols ($b_on B) (bound > 0), .text $t_on B"

fail=0
if [ "$n_shape" -ne 0 ]; then
    echo "release-window-shape: a default release window links $n_shape shaper symbols:" >&2
    nm -C "$off" | grep -E "$SHAPE_RE" | head -5 | sed 's/^/    /' >&2
    echo "D1 (a): rustybuzz and unicode-bidi are reached only through \`shaping\`." >&2
    fail=1
fi
if [ "$n_shape_on" -eq 0 ]; then
    echo "release-window-shape: a \`shaping\` window links no shaper symbol -- the pattern" >&2
    echo "matches nothing there, so the default's 0 proves nothing" >&2
    fail=1
fi
if [ "$g_shape" -le "$g_plain" ]; then
    echo "release-window-shape: \`shaping\` adds no package to the shell's \`fonts\` graph ($g_plain -> $g_shape):" >&2
    echo "the feature does not pull fulgurite-text, so the 0 above proves nothing" >&2
    fail=1
fi
if [ "$n_outline" -ne 0 ]; then
    echo "release-window-shape: a default release window links $n_outline outline symbols:" >&2
    nm -C "$off" | grep -E "$OUTLINE_RE" | head -5 | sed 's/^/    /' >&2
    echo "M82/T82.7: outlines are reached only through \`vector-text\`." >&2
    fail=1
fi
if [ "$n_outline_on" -eq 0 ]; then
    echo "release-window-shape: a \`vector-text\` window links no outline symbol -- the pattern" >&2
    echo "matches nothing there, so the default's 0 proves nothing" >&2
    fail=1
fi
if [ "$n_hooks" -ne 0 ]; then
    echo "release-window-shape: a default release window links $n_hooks test-hook symbols:" >&2
    nm -C "$off" | grep -E "$HOOKS_RE" | head -5 | sed 's/^/    /' >&2
    echo "M92/T92.25: the shot, the profiler and the placement are reached only through \`test-hooks\`." >&2
    fail=1
fi
if [ "$n_hooks_on" -eq 0 ]; then
    echo "release-window-shape: a \`test-hooks\` window links no test-hook symbol -- the pattern" >&2
    echo "matches nothing there, so the default's 0 proves nothing" >&2
    fail=1
fi
if [ "$n_refused" -ne "$n_vars" ]; then
    echo "release-window-shape: a default release window started with a test hook set, or did not name it:$not_refused" >&2
    echo "M92/T92.25: a hook that is set and ignored reads as a pass (a scale-2 leg at scale 1)." >&2
    fail=1
fi
if [ "$shot_rc" -ne 0 ] || [ "$shot_bytes" -le 0 ]; then
    echo "release-window-shape: the \`test-hooks\` window did not write its FULGURITE_SHOT frame (exit $shot_rc, $shot_bytes B):" >&2
    tail -3 "$tmp/on.log" | sed 's/^/    /' >&2
    echo "the refusal above is then a window that refuses everything" >&2
    fail=1
fi
if [ "$n_on" -eq 0 ]; then
    echo "release-window-shape: a reload build links no '$PATTERN' symbol -- the pattern" >&2
    echo "matches nothing, so the bound of 0 below proves nothing" >&2
    fail=1
fi
if [ -n "$XFAIL" ]; then
    if [ "$n_off" -ne 0 ]; then
        echo "release-window-shape: expected red -- $n_off recover symbols without reload ($XFAIL)"
    else
        echo "release-window-shape: expected red ($XFAIL), but the count is 0 -- remove XFAIL" >&2
        fail=1
    fi
elif [ "$n_off" -ne 0 ]; then
    echo "release-window-shape: a release window without reload links $n_off recovery symbols:" >&2
    nm -C --size-sort -S --radix=d "$off" | grep -E "$DEFINED_RE" | sort -k2 -n -r | head -5 | sed 's/^/    /' >&2
    echo "" >&2
    echo "M36's rule 3, as amended by M52/T52.7: a release build without" >&2
    echo "\`fulgurite-winit/reload\` links no recover:: symbol." >&2
    fail=1
fi
exit "$fail"
