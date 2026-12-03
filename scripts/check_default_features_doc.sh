#!/usr/bin/env bash
# M95/T95.19 (R-i-platform-5): a crate doc that lists its default
# features lists exactly the manifest's `default`.
#
# fulgurite-winit's crate doc said "The default is the clipboard, the
# software presenter, X11 and Wayland" while `[features] default` also held
# `fonts` and, since the owner reversed D7 (2026-11-20),
# `wayland-csd-adwaita`, which links a second rasteriser and font stack. A
# reader sizing a build from the rustdoc missed both.
#
# The form this holds is one sentence in a crate's `src/lib.rs` `//!`
# block: "The default features are `a`, `b` and `c`." -- every backticked
# name up to the sentence's full stop. Each such sentence must name the
# crate's `default` set exactly, both ways. A crate doc whose prose talks
# about the default set in any other words is the drift this exists for,
# so the crates whose default is not empty and carries a gating feature
# are required to have the sentence (REQUIRED below).
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

REQUIRED='fulgurite-winit fulgurite-wgpu'

python3 - "$REQUIRED" <<'PY'
import re, sys, glob, os, tomllib
required = set(sys.argv[1].split())
fail, seen = 0, 0
for lib in sorted(glob.glob("crates/*/src/lib.rs")):
    crate = lib.split("/")[1]
    doc = " ".join(l[3:].strip() for l in open(lib, encoding="utf-8") if l.startswith("//!"))
    m = re.search(r"The default features are (.*?)\.(\s|$)", doc)
    if not m:
        if crate in required:
            print(f"default-features: {crate}: no sentence \"The default features are ...\" in src/lib.rs")
            fail = 1
        continue
    seen += 1
    said = set(re.findall(r"`([^`]+)`", m.group(1)))
    manifest = tomllib.load(open(f"crates/{crate}/Cargo.toml", "rb"))
    default = set(manifest.get("features", {}).get("default", []))
    missing, extra = sorted(default - said), sorted(said - default)
    print(f"default-features: {crate}: doc {len(said)}, manifest {len(default)}, "
          f"missing from the doc: [{', '.join(missing)}], not in the manifest: [{', '.join(extra)}]")
    if missing or extra:
        fail = 1
if seen < len(required):
    print(f"default-features: read {seen} sentences, expected at least {len(required)} -- the reader is blind", file=sys.stderr)
    fail = 1
if fail:
    print("default-features: a crate doc's default set is not its manifest's -- fix the sentence (or the manifest)", file=sys.stderr)
sys.exit(fail)
PY
