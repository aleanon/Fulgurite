#!/usr/bin/env bash
# The consumers' sizes against absolute ceilings -- M101/T101.3
# (docs/plan-measured-regressions.md; Q5, decided 2026-12-13). In
# `just consumer-sizes`, in `check-extra`.
#
#   check_consumer_sizes.sh desktop   examples/minimal's .text, release, alone
#   check_consumer_sizes.sh android   examples/mobile's release package
#
# WHY IT EXISTS. Six milestones (M62 to M100) grew the default desktop's
# .text by 72,816 B and the Android package by 65,536 B, and no step said
# so until T100.41 measured them by hand:
#   - scripts/check_minimal_size.sh holds the desktop to +-2% of a headline
#     that is re-recorded whenever it fires, so growth in steps under 2%
#     accumulates (M62 to M64a: +51,232 B, never red);
#   - nothing read the package's size at all (`just mobile-drive` builds a
#     debug package and drives it).
# A size depends on neither the load nor the clock, so it can be judged in
# `just ci` (the owner's rule of 2026-11-21 concerns timings).
#
# THE CEILINGS are the bold figures of docs/results-consumers.md, "The size
# ceilings (M101/T101.3)". This script never re-anchors them: a ceiling
# moves only on the owner's ruling, recorded there with its attribution
# (plan §1 rule 5). On a failure it prints the code symbols by crate,
# largest first, so the growth is attributed in the failure.
#
# The android leg needs cargo-apk and the NDK, as `mobile-clippy` needs the
# Android target in the same tier; without them it exits 77, which fails
# `just ci` unless allowed (M43). The desktop leg runs first in the recipe,
# so a skipped package never hides a desktop failure.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

DOC=docs/results-consumers.md
leg=${1:?usage: check_consumer_sizes.sh desktop|android}

# ceiling LABEL -> "CEILING FIGURE COMMIT": the bold figure of the row whose
# first cell is LABEL, the figure it was set from, and that column's commit
ceiling() {
    python3 - "$DOC" "$1" <<'PY'
import re, sys
doc, label = sys.argv[1], sys.argv[2]
sec = open(doc).read()
i = sec.find("## The size ceilings (M101/T101.3)")
if i < 0:
    sys.exit(0)
sec = sec[i:]
j = sec.find("\n## ", 1)
sec = sec[: j if j > 0 else len(sec)]
rows = [l for l in sec.splitlines() if l.startswith(f"| {label} |")]
m = re.search(r"\| ([0-9,]+) B \| \*\*([0-9,]+) B\*\* \|\s*$", rows[0]) if len(rows) == 1 else None
c = re.search(r"\| figure at `([0-9a-f]{7,40})` \|", sec)
if m and c:
    print(m.group(2).replace(",", ""), m.group(1).replace(",", ""), c.group(1))
PY
}

by_crate() {
    nm -C -S --radix=d "$1" | python3 -c '
import re, sys
tot = {}
for line in sys.stdin:
    p = line.split(None, 3)
    if len(p) < 4 or p[2] not in "TtWw":
        continue
    m = re.search(r"([A-Za-z_][A-Za-z0-9_]*)::", p[3])
    k = m.group(1) if m else "(no crate path)"
    tot[k] = tot.get(k, 0) + int(p[1])
for k, v in sorted(tot.items(), key=lambda kv: -kv[1])[:15]:
    print(f"    {v:>10,} B  {k}")
'
}

# M101/T101.4: each run also prints the growth since the figure the ceiling
# was set from, so every close's log (target/ci/logs/<sha>/) says what its
# milestone added while the ceiling still holds.
judge() { # NAME MEASURED "CEILING FIGURE COMMIT" ATTRIBUTE-FROM
    local name=$1 got=$2 cap fig at from=$4
    read -r cap fig at <<<"$3"
    echo "consumer-sizes: $name $got B against a ceiling of $cap B ($((got - cap)) B, bound <= 0); $((got - fig)) B since the $fig B recorded at $at"
    [[ $cap =~ ^[0-9]+$ && $fig =~ ^[0-9]+$ ]] || { echo "consumer-sizes: could not read the ceiling row for $name in $DOC" >&2; return 1; }
    if [ "$got" -gt "$cap" ]; then
        echo "consumer-sizes: FAIL -- $name is $((got - cap)) B over its ceiling in $DOC" >&2
        echo "Code symbols by crate, largest first (\`just size-diff <base>\` attributes by symbol):" >&2
        by_crate "$from" >&2
        echo "A ceiling moves only on the owner's ruling, recorded beside it (docs/plan-measured-regressions.md §1 rule 5)." >&2
        return 1
    fi
}

case $leg in
desktop)
    cap=$(ceiling 'default desktop `.text`')
    [ -n "${cap// /}" ] || { echo "consumer-sizes: $DOC has no single ceiling row for the default desktop's .text" >&2; exit 1; }
    exe=$(cargo build --locked --release -q -p minimal --message-format=json | python3 -c '
import json, sys
exe = None
for line in sys.stdin:
    try: m = json.loads(line)
    except ValueError: continue
    if m.get("reason") == "compiler-artifact" and m.get("target", {}).get("name") == "minimal" and m.get("executable"):
        exe = m["executable"]
print(exe or "")
') || exit 1
    [ -n "$exe" ] && [ -f "$exe" ] || { echo "consumer-sizes: cargo reported no executable for minimal" >&2; exit 1; }
    text=$(size -A "$exe" | awk '$1 == ".text" {print $2}')
    [ -n "$text" ] || { echo "consumer-sizes: could not read .text from $exe" >&2; exit 1; }
    judge "the default desktop's .text (examples/minimal, release, alone)" "$text" "$cap" "$exe"
    ;;
android)
    cap=$(ceiling 'Android package')
    [ -n "${cap// /}" ] || { echo "consumer-sizes: $DOC has no single ceiling row for the Android package" >&2; exit 1; }
    sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}
    ndk=${ANDROID_NDK_ROOT:-$(ls -d "$sdk"/ndk/*/ 2>/dev/null | sort -V | tail -1)}; ndk=${ndk%/}
    target=x86_64-linux-android
    why=""
    { [ -n "$ndk" ] && [ -d "$ndk" ]; } || why="no NDK under $sdk/ndk"
    [ -n "$why" ] || cargo apk --help >/dev/null 2>&1 || why="no cargo-apk (cargo install cargo-apk)"
    [ -n "$why" ] || rustup target list --installed 2>/dev/null | grep -qx "$target" || why="the Rust target $target is not installed"
    [ -n "$why" ] || [ -f "$HOME/.android/debug.keystore" ] || why="no debug keystore at ~/.android/debug.keystore"
    if [ -n "$why" ]; then echo "consumer-sizes: android: skip -- $why"; exit 77; fi
    # The package T92.50 and T100.41 measured: release, no agent, signed with
    # the debug key (scripts/consumer_builds.sh, first-frame).
    tdir=${CARGO_TARGET_DIR:-target}
    apk=$tdir/release/apk/mobile.apk so=$tdir/$target/release/libmobile.so
    rm -f "$apk"
    log=$(mktemp); trap 'rm -f "$log"' EXIT
    ( unset ANDROID_SDK_ROOT; export ANDROID_HOME=$sdk ANDROID_NDK_ROOT=$ndk
      CARGO_APK_RELEASE_KEYSTORE=$HOME/.android/debug.keystore CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android \
          cargo apk build -q -p mobile --lib --release --target "$target" ) >"$log" 2>&1 \
        || { tail -20 "$log" >&2; echo "consumer-sizes: android: cargo apk build failed" >&2; exit 1; }
    [ -f "$apk" ] || { echo "consumer-sizes: android: cargo apk build wrote no $apk" >&2; exit 1; }
    judge "the Android package (examples/mobile, release)" "$(stat -c %s "$apk")" "$cap" "$so"
    ;;
*) echo "consumer-sizes: unknown leg '$leg' (desktop or android)" >&2; exit 2 ;;
esac
