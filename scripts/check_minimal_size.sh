#!/usr/bin/env bash
# The desktop binary's size, gated -- M92/T92.2 (R-g-mem-11). Part of
# `just release-window-shape`.
#
# The firmware's `.text` is held to 1% of its headline by
# scripts/check_text.sh. Nothing held a desktop binary: fixtures/binsize
# is a record that cannot fail, and scripts/release_window_shape.sh prints
# `examples/minimal`'s `.text` beside its symbol counts and judges only
# the counts. So eleven milestones of widgets, shaping, images, menus and
# windows could each add to every window and no step would say so.
#
# This builds `examples/minimal` in release, ALONE (`-p minimal`, so no
# other package's features are unified into it), and compares its `.text`
# with the headline row of docs/results-embedded.md ("The profile a
# consumer ships"). A difference above TOLERANCE_PCT either way fails:
# growth is the regression, and a shrink the doc does not record is a
# stale headline. Numbers are stated once, in the results doc.
#
# When it fires it prints the `.text` symbol bytes per crate, largest
# first, so the growth is attributed in the failure and not in a second
# investigation. The doc keeps the same table at the headline's commit.
#
# The profile is Cargo's default release. The firmware gates left it for
# `size` on 2026-11-18 (D15, docs/plan-goal-fixes-d06e7bec.md §4); D15
# names the firmware's ceiling, K4 and stack only, so this desktop gate
# stays where its headline was measured.
#
# The binary is the one cargo reports having built, as in
# scripts/lib/firmware.sh, so CARGO_TARGET_DIR cannot leave this judging a
# stale ./target.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

DOC=docs/results-embedded.md
TOLERANCE_PCT=2

exe=$(cargo build --release -q -p minimal --message-format=json | python3 -c '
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
    sys.exit("minimal-size: cargo reported no executable for minimal")
print(exe)
') || exit 1

text=$(size -A "$exe" | awk '$1 == ".text" {print $2}')
[ -n "$text" ] || { echo "minimal-size: could not read .text from $exe" >&2; exit 1; }

# The headline: the one `| `examples/minimal` `.text` | **N B** |` row.
head=$(python3 - "$DOC" <<'PY'
import re, sys
m = re.findall(r"^\| `examples/minimal` `\.text` \| \*\*([0-9,]+) B\*\*", open(sys.argv[1]).read(), re.M)
print(m[0].replace(",", "") if len(m) == 1 else "")
PY
)
[ -n "$head" ] || { echo "minimal-size: $DOC has no single headline row for examples/minimal's .text" >&2; exit 1; }

# Per-crate totals of the code symbols, largest first. The crate is the
# first path segment of the demangled name (`<T as a::B>::f` counts for
# the first crate it names), which is coarse and is enough to say where
# growth landed.
by_crate() {
    nm -C -S --radix=d "$exe" | python3 -c '
import re, sys
tot = {}
for line in sys.stdin:
    p = line.split(None, 3)
    if len(p) < 4 or p[2] not in "TtWw":
        continue
    m = re.search(r"([A-Za-z_][A-Za-z0-9_]*)::", p[3])
    k = m.group(1) if m else "(no crate path)"
    tot[k] = tot.get(k, 0) + int(p[1])
for k, v in sorted(tot.items(), key=lambda kv: -kv[1])[:20]:
    print(f"    {v:>10,} B  {k}")
'
}

delta=$(awk -v t="$text" -v h="$head" 'BEGIN { printf "%.2f", 100 * (t - h) / h }')
over=$(awk -v d="$delta" -v tol="$TOLERANCE_PCT" 'BEGIN { d = d < 0 ? -d : d; print (d > tol) ? 1 : 0 }')
echo "minimal-size: examples/minimal .text $text B measured, $head B in the results doc's headline (delta $delta%, tolerance $TOLERANCE_PCT%)"
if [ "${MINIMAL_SIZE_BY_CRATE:-0}" = 1 ]; then by_crate; fi
if [ "$over" -eq 1 ]; then
    echo "minimal-size: the release window's .text is $delta% off the headline in $DOC, over the $TOLERANCE_PCT% tolerance ($((text - head)) B)" >&2
    echo "Code symbols by crate, largest first:" >&2
    by_crate >&2
    echo "" >&2
    echo "Growth is the regression: find it above, or re-measure and rewrite the" >&2
    echo "headline row with the reason, in the commit that moved it." >&2
    exit 1
fi
