#!/usr/bin/env bash
# M92/T92.97 (R-g-deps-9, R-g-api-13): what a crate's manifest owes a
# consumer who reads it, held for every library crate under crates/.
#
# The review found the crates declaring `MIT OR Apache-2.0` with neither
# text in the repository, every internal dependency a bare `path` (which
# `cargo publish` refuses), and no description or repository on any of
# them. Publishing is not a goal of M92 (D10), so this does not publish; it
# holds the facts a consumer of a git or path dependency reads too:
#
#   * LICENCE: `cargo package --list` of each crate names LICENSE-MIT and
#     LICENSE-APACHE (each crate links the root's texts);
#   * METADATA: each has a description and a repository;
#   * VERSIONS: each normal or build dependency on another workspace crate
#     carries a version beside its path.
#   * SHARED VERSIONS (R-g-deps-11): an external dependency two or more
#     manifests name is a `[workspace.dependencies]` entry, named with
#     `workspace = true` -- except where SHARED_EXEMPT says why not -- and
#     the coupled pairs are one version each in Cargo.lock (COUPLED).
#   * MSRV (R-g-deps-8): every workspace package states a `rust-version`,
#     and it is the major.minor `rust-toolchain.toml` pins, which reaches
#     no consumer by itself.
#
# Prints each count beside its bound. Offline: `cargo metadata` and
# `cargo package --list` resolve nothing over the network.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

# The lock as committed, read before cargo runs: `cargo metadata` rewrites
# a lock it can resolve differently, which would hide a second version of a
# coupled crate from the check below.
lock=$(cat Cargo.lock)
meta=$(cargo metadata --offline --format-version 1 --no-deps 2>/dev/null) || {
    echo "manifests: cargo metadata failed -- not a verdict" >&2
    exit 1
}
pin=$(sed -nE 's/^channel = "([0-9]+\.[0-9]+)(\.[0-9]+)?"$/\1/p' rust-toolchain.toml)
[ -n "$pin" ] || { echo "manifests: no channel read from rust-toolchain.toml -- not a verdict" >&2; exit 1; }
report=$(PIN="$pin" python3 -c '
import json, os, sys
d = json.load(sys.stdin)
pin = os.environ["PIN"]
ws = {p["name"] for p in d["packages"]}
libs = [p for p in d["packages"] if "/crates/" in p["manifest_path"]]
bad = []
for p in d["packages"]:
    if p.get("rust_version") != pin:
        bad.append("%s: rust-version %s, the pin is %s" % (p["name"], p.get("rust_version"), pin))
for p in libs:
    for k in ("description", "repository"):
        if not p.get(k):
            bad.append("%s: no %s" % (p["name"], k))
    for dep in p["dependencies"]:
        if dep["name"] in ws and dep.get("kind") in (None, "build") and dep.get("path") and dep["req"] == "*":
            bad.append("%s: depends on %s by path with no version" % (p["name"], dep["name"]))
print(len(libs))
print(" ".join(sorted(p["name"] for p in libs)))
for b in bad:
    print(b)
' <<<"$meta") || {
    echo "manifests: reading cargo metadata failed -- not a verdict" >&2
    exit 1
}
n_libs=$(sed -n 1p <<<"$report")
libs=$(sed -n 2p <<<"$report")
problems=$(sed -n '3,$p' <<<"$report")

no_licence=""
for c in $libs; do
    list=$(cargo package -p "$c" --list --offline --allow-dirty 2>/dev/null)
    for f in LICENSE-MIT LICENSE-APACHE; do
        grep -qx "$f" <<<"$list" || no_licence="$no_licence $c:$f"
    done
done
# winit: the window crate takes it without its default back ends
# (M92/T92.20), and `examples/wake-gate` with them, on purpose.
SHARED_EXEMPT='winit'
COUPLED='accesskit ttf-parser'
shared=$(SHARED_EXEMPT="$SHARED_EXEMPT" python3 - <<'PY'
import glob, os, tomllib
exempt = set(os.environ["SHARED_EXEMPT"].split())
ws = tomllib.load(open("Cargo.toml", "rb"))
members = ws["workspace"]["members"]
names = {}
for m in members:
    d = tomllib.load(open(os.path.join(m, "Cargo.toml"), "rb"))
    tables = [d.get(k, {}) for k in ("dependencies", "dev-dependencies", "build-dependencies")]
    for t in d.get("target", {}).values():
        tables += [t.get(k, {}) for k in ("dependencies", "dev-dependencies")]
    for t in tables:
        for name, v in t.items():
            if isinstance(v, dict) and ("path" in v or v.get("workspace")):
                continue
            names.setdefault(name, []).append(m)
for name, ms in sorted(names.items()):
    if len(ms) > 1 and name not in exempt:
        print("%s: its version is written in %d manifests (%s), not once in [workspace.dependencies]" % (name, len(ms), ", ".join(ms)))
PY
) || { echo "manifests: reading the members' manifests failed -- not a verdict" >&2; exit 1; }
for c in $COUPLED; do
    v=$(awk -v n="$c" '$0 == "name = \"" n "\"" { getline; print }' <<<"$lock" | sort -u)
    k=$(grep -c . <<<"$v" || true)
    if [ "$k" -ne 1 ]; then
        shared="$shared${shared:+
}$c: $k versions in Cargo.lock ($(tr '\n' ' ' <<<"$v")), want 1"
    fi
done
problems="$problems${shared:+
$shared}"
problems=$(grep . <<<"$problems" || true)
n_meta=$(grep -c . <<<"$problems" || true)
jq_count() { python3 -c 'import json,sys; print(len(json.load(sys.stdin)["packages"]))' <<<"$meta"; }
n_lic=$(wc -w <<<"$no_licence")
echo "manifests: $(jq_count) packages, MSRV pin $pin; $n_libs library crates (bound >= 10); without a licence text in their package: $n_lic (bound 0); metadata, version, shared-version or MSRV problems: $n_meta (bound 0)"
fail=0
if [ "$n_libs" -lt 10 ]; then
    echo "manifests: read $n_libs library crates under crates/, expected at least 10 -- the read is blind" >&2
    fail=1
fi
if [ "$n_lic" -ne 0 ]; then
    echo "manifests: a package carries no licence text:$no_licence" >&2
    fail=1
fi
if [ "$n_meta" -ne 0 ]; then
    sed 's/^/manifests: /' <<<"$problems" >&2
    fail=1
fi
exit $fail
