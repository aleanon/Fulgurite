"""The body of scripts/check_test_counts.sh: cargo's JSON on stdin, the
allow file as argv[1], and `--judge-absent` as argv[2] when the selection
is the one the allow file is written for (dev-shape's), or `--alone PKG`
when it is one crate built alone (M95/T95.19, Q9). See that script's
header."""
import json, os, re, subprocess, sys

# Line-buffered, so a refusal on stderr lands after the line it follows.
sys.stdout.reconfigure(line_buffering=True)

allow = {}
if os.path.exists(sys.argv[1]):
    for line in open(sys.argv[1]):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        key, _, why = line.partition(":")
        allow[key.strip()] = why.strip()
justfile = open("justfile").read()

bins = []
for line in sys.stdin:
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if m.get("reason") != "compiler-artifact" or not m.get("executable"):
        continue
    if m["target"]["kind"] != ["test"]:
        continue
    # package_id: `path+file:///dir#name@ver`, or `path+file:///dir#ver`
    # when the package is named after its directory.
    frag = m["package_id"].rsplit("#", 1)[-1]
    pkg = frag.split("@")[0] if "@" in frag else os.path.basename(os.path.dirname(m["manifest_path"]))
    bins.append((f"{pkg}/{m['target']['name']}", m["executable"]))

zero, allowed, bad = [], 0, 0
for key, exe in sorted(bins):
    r = subprocess.run([exe, "--list", "--format", "terse"], capture_output=True, text=True)
    n = sum(1 for l in r.stdout.splitlines() if l.endswith(": test"))
    if r.returncode != 0:
        print(f"{key}: --list failed (exit {r.returncode})", file=sys.stderr)
        bad += 1
        continue
    # M94, R-h-close-28: cargo-nextest lists a binary twice, the second
    # time with `--ignored`, and skips what that answer names. A
    # `harness = false` main that ignores the flag names its test both
    # times, so nextest never ran it while this count read 1.
    ri = subprocess.run([exe, "--list", "--format", "terse", "--ignored"], capture_output=True, text=True)
    ni = sum(1 for l in ri.stdout.splitlines() if l.endswith(": test"))
    print(f"{key}: {n} tests" + (f", {ni} of them ignored" if ni else ""))
    if n and ni >= n:
        print(f"test-counts: {key} lists all {n} of its tests as ignored too, so cargo-nextest skips "
              f"every one -- a `harness = false` main must answer `--list --ignored` with nothing "
              f"(tests/diagnostic_hook.rs shows how)", file=sys.stderr)
        bad += 1
        continue
    if n:
        continue
    zero.append(key)
    why = allow.get(key)
    if why is None:
        print(f"test-counts: {key} lists ZERO tests -- a cfg compiled it out in this selection; "
              f"run it where it has tests, or allow it in {sys.argv[1]} with the reason", file=sys.stderr)
        bad += 1
    elif why == "justfile":
        p, t = key.split("/", 1)
        if not re.search(rf"-p {re.escape(p)}\b[^\n]*--test {re.escape(t)}\b", justfile):
            print(f"test-counts: {key} lists ZERO tests here and is allowed as run alone by the "
                  f"justfile, but no justfile line runs `-p {p} ... --test {t}`", file=sys.stderr)
            bad += 1
        else:
            allowed += 1
    else:
        allowed += 1
# M94/T94.16 (R-h-gates-5): an allowance is checked as well as consulted.
# One for a binary that lists tests here is stale, and would silently
# excuse it the day a cfg compiled it out; one that names no binary of
# the selection excuses nothing (judged only on the selection the file is
# written for, since another one builds other binaries).
present = {k for k, _ in bins}
judge_absent = len(sys.argv) > 2 and sys.argv[2] == "--judge-absent"
# `--alone PKG` (M95/T95.19, R-i-gates-6, the owner's Q9): the selection
# is one crate built alone, and the allow file lists every crate's
# entries; only PKG's are judged, absent ones included.
alone = sys.argv[3] if len(sys.argv) > 3 and sys.argv[2] == "--alone" else None
if alone:
    allow = {k: v for k, v in allow.items() if k.split("/", 1)[0] == alone}
    judge_absent = True
stale = 0
for key in sorted(allow):
    if key in present and key not in zero:
        print(f"test-counts: {key} is allowed in {sys.argv[1]} to list zero tests and lists tests here: "
              f"the allowance is stale -- remove it", file=sys.stderr)
        stale += 1
    elif key not in present and judge_absent:
        print(f"test-counts: {key} is allowed in {sys.argv[1]} and no such test binary is in the selection: "
              f"the allowance excuses nothing -- remove it", file=sys.stderr)
        stale += 1
bad += stale
print(f"zero-test binaries: {len(zero)} of {len(bins)} (allowed {allowed}); stale allowances {stale} (bound 0); "
      f"unallowed {len(zero) - allowed}")
sys.exit(1 if bad else 0)
