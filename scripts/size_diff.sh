#!/usr/bin/env bash
# Where a consumer's bytes went between two commits -- M101/T101.0
# (docs/plan-measured-regressions.md). A measurement recipe, not a gate.
#
#   just size-diff <base> [head] [minimal|mobile]
#
# Builds the consumer at both commits, each in a detached worktree under
# target/m101/ (never target/ci) with a CARGO_TARGET_DIR of its own, and
# prints:
#   - the section sizes on each side (.text, .rodata, file);
#   - code symbol bytes by crate, the crates that moved, largest first;
#   - within the crates that grew, the symbols that grew;
#   - for every function name with more than one instantiation on either
#     side, the count on each side, so a duplicated monomorphisation shows
#     as a count and not as a guess.
# The crate is the first path segment of the demangled name, as in
# scripts/check_minimal_size.sh; `<T as a::B>::f` counts for the first
# crate it names, which is coarse and is said so in the output.
#
#   minimal  `cargo build --release -p minimal`, alone (the desktop gate's
#            build and `just consumers size`'s "default")
#   mobile   `cargo apk build -p mobile --lib --release --target
#            x86_64-linux-android`, the library the package carries
#            (unstripped; the package stores it as is)
#
# A side that fails to build is named and the recipe exits 1: a diff
# against a stale binary is the shape M92 found in scripts/lib/firmware.sh.
# HEAD defaults to the working tree's HEAD commit (not uncommitted edits).
# The report is also written to target/m101/size-diff-<what>-<base>-<head>.txt.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

base=${1:?usage: size_diff.sh <base> [head] [minimal|mobile]}
head=${2:-HEAD}
what=${3:-minimal}
case $what in minimal|mobile) ;; *) echo "size-diff: unknown consumer '$what' (minimal or mobile)" >&2; exit 2 ;; esac

ROOT=$PWD
W=$ROOT/target/m101
mkdir -p "$W"

resolve() { git rev-parse --verify -q "$1^{commit}" || { echo "size-diff: '$1' is not a commit" >&2; exit 2; }; }
b=$(resolve "$base"); h=$(resolve "$head")
bs=${b:0:8}; hs=${h:0:8}
[ "$b" != "$h" ] || { echo "size-diff: base and head are the same commit ($bs)" >&2; exit 2; }

worktree() { # sha -> path
    local sha=$1 p=$W/wt-$1
    if [ ! -d "$p" ]; then
        git worktree add -q --detach "$p" "$sha" >/dev/null 2>&1 \
            || { echo "size-diff: could not add a worktree for $sha" >&2; return 1; }
    fi
    [ "$(git -C "$p" rev-parse HEAD)" = "$sha" ] || { echo "size-diff: $p is not at $sha" >&2; return 1; }
    echo "$p"
}

android_env() {
    local sdk ndk
    sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}
    ndk=${ANDROID_NDK_ROOT:-$(ls -d "$sdk"/ndk/*/ 2>/dev/null | sort -V | tail -1)}; ndk=${ndk%/}
    [ -n "$ndk" ] && [ -d "$ndk" ] || { echo "size-diff: mobile: no NDK under $sdk/ndk" >&2; return 1; }
    cargo apk --help >/dev/null 2>&1 || { echo "size-diff: mobile: no cargo-apk" >&2; return 1; }
    unset ANDROID_SDK_ROOT; export ANDROID_HOME=$sdk ANDROID_NDK_ROOT=$ndk
    # Signed with the debug key, as scripts/consumer_builds.sh packages it.
    export CARGO_APK_RELEASE_KEYSTORE=$HOME/.android/debug.keystore CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
}

build_side() { # label sha -> path of a copied artifact
    local label=$1 sha=$2 wt out log
    wt=$(worktree "$sha") || return 1
    # A target directory per commit. One shared between the two worktrees
    # served the head build the base's `fulgurite-macros` proc-macro (the
    # two path packages hash to the same artifact name), and the head side
    # failed with three unresolved macro imports.
    export CARGO_TARGET_DIR=$W/size-target-${sha:0:8}
    out=$W/size-$what-${sha:0:8}
    log=$W/size-$what-${sha:0:8}.log
    if [ "$what" = minimal ]; then
        local exe
        exe=$( cd "$wt" && cargo build --locked --release -q -p minimal --message-format=json 2>"$log" | python3 -c '
import json, sys
exe = None
for line in sys.stdin:
    try: m = json.loads(line)
    except ValueError: continue
    if m.get("reason") == "compiler-artifact" and m.get("target", {}).get("name") == "minimal" and m.get("executable"):
        exe = m["executable"]
print(exe or "")
') || true
        [ -n "$exe" ] && [ -f "$exe" ] || { tail -15 "$log" >&2; echo "size-diff: the $label side ($sha) did not build minimal (see $log)" >&2; return 1; }
        cp "$exe" "$out"
    else
        ( cd "$wt" && android_env && cargo apk build -q -p mobile --lib --release --target x86_64-linux-android ) >"$log" 2>&1 \
            || { tail -15 "$log" >&2; echo "size-diff: the $label side ($sha) did not build the mobile library (see $log)" >&2; return 1; }
        local so=$CARGO_TARGET_DIR/x86_64-linux-android/release/libmobile.so
        [ -f "$so" ] && [ "$so" -nt "$wt/Cargo.toml" ] \
            || { echo "size-diff: the $label side ($sha) left no libmobile.so" >&2; return 1; }
        cp "$so" "$out"
    fi
    echo "$out"
}

echo "size-diff: $what, base $bs, head $hs (release, a target directory per commit under $W)"
B=$(build_side base "$b") || exit 1
H=$(build_side head "$h") || exit 1

report=$W/size-diff-$what-$bs-$hs.txt
python3 - "$B" "$H" "$bs" "$hs" <<'PY' | tee "$report"
import re, subprocess, sys
from collections import defaultdict

def sections(path):
    out = {}
    for line in subprocess.run(["size", "-A", path], capture_output=True, text=True, check=True).stdout.splitlines():
        p = line.split()
        if len(p) >= 2 and p[0] in (".text", ".rodata", ".data.rel.ro", ".eh_frame"):
            out[p[0]] = int(p[1])
    import os
    out["file"] = os.path.getsize(path)
    return out

HASH = re.compile(r"::h[0-9a-f]{16}$")
def symbols(path, kinds="TtWw"):
    res = subprocess.run(["nm", "-C", "-S", "--radix=d", path], capture_output=True, text=True, check=True).stdout
    by_name = defaultdict(lambda: [0, 0])  # name -> [bytes, instances]
    for line in res.splitlines():
        p = line.split(None, 3)
        if len(p) < 4 or p[2] not in kinds:
            continue
        name = HASH.sub("", p[3])
        by_name[name][0] += int(p[1]); by_name[name][1] += 1
    return by_name

CRATE = re.compile(r"([A-Za-z_][A-Za-z0-9_]*)::")
def crate(name):
    m = CRATE.search(name)
    return m.group(1) if m else "(no crate path)"

bpath, hpath, bs, hs = sys.argv[1:5]
sb, sh = sections(bpath), sections(hpath)
print(f"\nsections        {bs:>12} {hs:>12} {'delta':>10}")
for k in ("file", ".text", ".rodata", ".data.rel.ro", ".eh_frame"):
    if k in sb or k in sh:
        a, c = sb.get(k, 0), sh.get(k, 0)
        print(f"  {k:<13} {a:>12,} {c:>12,} {c - a:>+10,}")

nb, nh = symbols(bpath), symbols(hpath)
cb, ch = defaultdict(int), defaultdict(int)
for n, (s, _) in nb.items(): cb[crate(n)] += s
for n, (s, _) in nh.items(): ch[crate(n)] += s
tb, th = sum(cb.values()), sum(ch.values())
print(f"\ncode symbols by crate (first path segment of the demangled name), total {tb:,} -> {th:,} ({th - tb:+,} B)")
rows = sorted(set(cb) | set(ch), key=lambda k: -abs(ch[k] - cb[k]))
for k in rows[:30]:
    d = ch[k] - cb[k]
    if d == 0: break
    print(f"  {d:>+10,} B  {k:<28} {cb[k]:>10,} -> {ch[k]:,}")

grew = [k for k in rows[:12] if ch[k] - cb[k] > 0]
for k in grew:
    names = set(n for n in nb if crate(n) == k) | set(n for n in nh if crate(n) == k)
    ds = sorted(names, key=lambda n: -((nh.get(n, [0, 0])[0]) - (nb.get(n, [0, 0])[0])))
    print(f"\n  symbols that grew in {k} (largest first; 'new' = absent at base)")
    shown = 0
    for n in ds:
        d = nh.get(n, [0, 0])[0] - nb.get(n, [0, 0])[0]
        if d <= 0 or shown >= 15: break
        tag = "new" if n not in nb else f"{nb[n][1]}x->{nh[n][1]}x"
        print(f"    {d:>+9,} B  {tag:<9} {n[:150]}")
        shown += 1

rb, rh = symbols(bpath, "Rr"), symbols(hpath, "Rr")
trb, trh = sum(v[0] for v in rb.values()), sum(v[0] for v in rh.values())
print(f"\nread-only data symbols (nm R/r; unnamed literals are not symbols), total {trb:,} -> {trh:,} ({trh - trb:+,} B); largest movers:")
for n in sorted(set(rb) | set(rh), key=lambda n: -abs(rh.get(n, [0, 0])[0] - rb.get(n, [0, 0])[0]))[:15]:
    d = rh.get(n, [0, 0])[0] - rb.get(n, [0, 0])[0]
    if d == 0: break
    print(f"  {d:>+9,} B  {n[:140]}")

print("\ninstantiations: function names with more than one copy on either side, by bytes at head (top 25)")
multi = [n for n in set(nb) | set(nh) if nb.get(n, [0, 0])[1] > 1 or nh.get(n, [0, 0])[1] > 1]
multi.sort(key=lambda n: -nh.get(n, [0, 0])[0])
for n in multi[:25]:
    a, c = nb.get(n, [0, 0]), nh.get(n, [0, 0])
    print(f"  {a[1]:>4}x {a[0]:>9,} B -> {c[1]:>4}x {c[0]:>9,} B  {n[:140]}")
mb = sum(v[0] for v in nb.values() if v[1] > 1); mh = sum(v[0] for v in nh.values() if v[1] > 1)
xb = sum(v[0] * (v[1] - 1) / v[1] for v in nb.values() if v[1] > 1); xh = sum(v[0] * (v[1] - 1) / v[1] for v in nh.values() if v[1] > 1)
print(f"  in all: multi-copy names {mb:,} -> {mh:,} B; bytes beyond the first copy {int(xb):,} -> {int(xh):,} B")
PY
rc=${PIPESTATUS[0]}
echo "size-diff: report written to $report"
exit "$rc"
