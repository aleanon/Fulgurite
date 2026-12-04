#!/usr/bin/env bash
# M95/T95.13 (R-i-gates-2): every variable a gate reads as a knob is
# cleared by `just ci` before its first step, or kept there with a reason.
#
# scripts/ci.sh clears CLEAR_PREFIXES and CLEAR_NAMES from the shell it
# starts in and keeps CLEAR_KEEP (recorded). An inherited knob the lists
# miss narrows a gate silently and the record calls it a pass: before
# T95.13 an exported FULGURITE_DRIVE_LEGS ran one widget-drive leg of six,
# and SELFTEST_ONLY one self-test plant of a hundred.
#
# A knob is a variable read WITH A DEFAULT -- `${X:-..}`, `${X-..}`,
# `${X:=..}`, `${X:+..}`, `${X+..}` in a script or the justfile,
# `os.environ.get("X"` / `os.getenv("X"` in Python, `env::var("X")` /
# `env::var_os("X")` / `option_env!("X")` in Rust -- in tracked files under
# scripts/ (plants excluded), the justfile, crates/, examples/, fixtures/,
# benches/ and benches-competitive/. `${X:?}` is a required local, not a
# knob. SYSTEM below are the environment's own (a display, cargo's build
# script variables, a home), each with why it is not cleared.
#
# M96/T96.8 (R-j-gates-2): and the TOOLS' own -- variables no file here
# reads, read by the interpreter or tool a gate runs on, each of which
# turns a failing gate into a pass. TOOLS below names them, with what each
# does; the check RUNS ci.sh's clearing (`scripts/ci.sh --print-env`) with
# every one set, and fails on any that survives. A control variable set
# beside them must survive, so a clearing that empties the whole
# environment is refused too.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

python3 - <<'PY'
import re, subprocess, sys

# Not cleared by `just ci`, and why.
SYSTEM = {
    "DISPLAY": "recorded; the live gates' display",
    "WAYLAND_DISPLAY": "each live leg names or unsets it (live_gate.sh)",
    "XDG_RUNTIME_DIR": "the session's runtime directory",
    "XDG_SESSION_TYPE": "the session's kind, printed by resources.sh",
    "TMPDIR": "where temporary files go",
    "CARGO_HOME": "where cargo keeps its registry",
    "CARGO": "cargo sets it for build scripts and tests",
    "CARGO_MANIFEST_DIR": "cargo sets it",
    "TARGET": "cargo sets it for build scripts",
    "ANDROID_HOME": "the SDK's location (mobile-drive, not a ci step)",
    "ANDROID_SDK_ROOT": "the SDK's location",
    "ANDROID_NDK_ROOT": "the NDK's location",
}
SYSTEM_PREFIXES = ("CARGO_CFG_", "CARGO_FEATURE_", "DEP_")

ci = open("scripts/ci.sh", encoding="utf-8").read()
def array(name):
    m = re.search(rf"^{name}=\(\n(.*?)^\)", ci, re.M | re.S)
    if not m:
        sys.exit(f"ci-env: scripts/ci.sh has no {name}=( ... ) array -- the parse is blind")
    return [l.strip() for l in m.group(1).splitlines() if l.strip() and not l.strip().startswith("#")]
prefixes, names, keep = array("CLEAR_PREFIXES"), set(array("CLEAR_NAMES")), set(array("CLEAR_KEEP"))

files = subprocess.run(
    ["git", "ls-files", "-co", "--exclude-standard", "scripts", "justfile", "crates",
     "examples", "fixtures", "benches", "benches-competitive"],
    capture_output=True, text=True, check=True).stdout.split()
PATS = [
    r"\$\{([A-Z][A-Z0-9_]+)(?::?[-=+])",
    r"os\.environ\.get\(\s*\"([A-Z][A-Z0-9_]+)\"",
    r"os\.getenv\(\s*\"([A-Z][A-Z0-9_]+)\"",
    r"env::var(?:_os)?\(\s*\"([A-Z][A-Z0-9_]+)\"",
    r"option_env!\(\s*\"([A-Z][A-Z0-9_]+)\"",
]
read = {}
nfiles = 0
for f in files:
    if "selftest/plants/" in f or not re.search(r"\.(sh|py|rs)$|^justfile$", f):
        continue
    try:
        s = open(f, encoding="utf-8").read()
    except (OSError, UnicodeDecodeError):
        continue
    nfiles += 1
    for p in PATS:
        for m in re.finditer(p, s):
            read.setdefault(m.group(1), f)

bad = []
cleared = kept = system = 0
for v in sorted(read):
    if v in keep:
        kept += 1
    elif v in names or v.startswith(tuple(prefixes)):
        cleared += 1
    elif v in SYSTEM or v.startswith(SYSTEM_PREFIXES):
        system += 1
    else:
        bad.append(v)
        print(f"ci-env: {v} (read with a default in {read[v]}) is neither cleared nor kept by scripts/ci.sh "
              f"-- an inherited value would narrow `just ci` silently")
print(f"ci-env: {len(read)} knobs read in {nfiles} files -- {cleared} cleared by ci.sh, {kept} kept and recorded, "
      f"{system} the environment's own, {len(bad)} neither (bound 0)")
# Positive control: a reader that found nothing would pass the loop.
if len(read) < 50 or "FULGURITE_DRIVE_LEGS" not in read or "SELFTEST_ONLY" not in read:
    sys.exit(f"ci-env: read {len(read)} knobs, expected at least 50 including FULGURITE_DRIVE_LEGS and "
             f"SELFTEST_ONLY -- the scan is blind")

# T96.8: the tools' own, cleared by running the clearing itself.
TOOLS = {
    "PYTHONOPTIMIZE": "1 strips every Python assert, the verdict of 137 drive asserts",
    "PYTHONPATH": "puts the shell's modules ahead of the standard library",
    "NEXTEST_RETRIES": "turns a failing test into a pass on a retry",
    "NEXTEST_NO_TESTS": "`pass` undoes the refusal of a nextest line that ran nothing",
    "NEXTEST_PROFILE": "selects another profile's retries and timeouts",
    "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER": "`true` runs every test binary as `true`",
    "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS": "builds every host crate with other flags",
    "RUSTC_WRAPPER": "replaces the compiler",
    "RUSTC_WORKSPACE_WRAPPER": "replaces the compiler for the workspace's own crates",
    "RUSTC": "names another compiler",
    "RUSTDOC": "names another rustdoc, which runs the doctests",
}
CONTROL = "CI_ENV_CONTROL_KEPT"
import os
env = dict(os.environ, **{k: "true" for k in TOOLS}, **{CONTROL: "1"})
r = subprocess.run(["bash", "scripts/ci.sh", "--print-env"], env=env, capture_output=True, text=True)
left = set(r.stdout.split())
if r.returncode != 0:
    sys.exit(f"ci-env: `scripts/ci.sh --print-env` exited {r.returncode}: {r.stderr.strip()[:200]}")
for k, why in TOOLS.items():
    if k in left:
        bad.append(k)
        print(f"ci-env: {k} survives scripts/ci.sh's clearing -- an inherited one {why}, and the record would "
              f"call that run green")
print(f"ci-env: {len(TOOLS)} tool variables set for `scripts/ci.sh --print-env` -- "
      f"{sum(k not in left for k in TOOLS)} cleared, {sum(k in left for k in TOOLS)} survive (bound 0); "
      f"the control {CONTROL} {'survives' if CONTROL in left else 'was cleared too'}")
if CONTROL not in left:
    sys.exit(f"ci-env: the clearing removed {CONTROL}, which no list names -- it is clearing the whole "
             f"environment, and every check above would pass on that")
if bad:
    sys.exit("ci-env: add it to CLEAR_NAMES (or a CLEAR_PREFIXES entry) in scripts/ci.sh, or to CLEAR_KEEP if "
             "the run must take it from the shell (it is then recorded)")
PY
