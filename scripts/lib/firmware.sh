# Build the embedded fixture's firmwares and say where cargo put them
# (M43/T43.4; four binaries since M52/T52.1). Sourced by
# scripts/check_text.sh and scripts/check_bss.sh.
#
#   source scripts/lib/firmware.sh
#   firmware_build || exit 1
#   # FIRMWARE          the paint-only binary (`firmware`)
#   # FIRMWARE_BINS     every gated binary's name, paint-only first
#   # firmware_path N   the linked binary for name N
#   # FIRMWARE_SHEET    `lss` or `hand`: which `SHEET` the build linked
#
# WHY THE PATH COMES FROM CARGO. Both scripts used to read a hard-coded
# `target/thumbv7em-none-eabihf/release/firmware`. With CARGO_TARGET_DIR
# set, cargo built somewhere else and the scripts judged whatever stale
# binary sat in ./target -- and passed (R11-F6). The path now comes from
# cargo's own report of the artifact it produced
# (`--message-format=json`, the `compiler-artifact` record for each bin),
# so it follows CARGO_TARGET_DIR, a `[build] target-dir` in a config
# file, or anything else that moves it.
#
# WHY FOUR (M52/T52.1, R11-F4). `firmware` lays out and paints one frame.
# It never dispatches, binds or cascades, so M29 and M33 grew all three
# with every gate green. The other three link what a device does
# (fixtures/embedded/src/bin/, and docs/results-embedded.md for what each
# costs). One cargo call builds all four.
#
# WHICH SHEET (M91/T91.45, R-scripts-gates-8). The fixture's build.rs
# sets `cfg(fulgurite_lss_sheet)` when FULGURITE_SHEET=lss, and that cfg
# is what makes `SHEET` an `include_lss!`. Cargo reports the cfgs a build
# script set in its `build-script-executed` record, fresh build or cached,
# so FIRMWARE_SHEET is read from there: from cargo's account of the build
# and not from the binary, whose `.text` and `.rodata` K1 compares and a
# marker would change. No record for the fixture is an error, not `hand`.

# WHICH PROFILE (M92/T92.2, R-g-emb-9). FULGURITE_FIRMWARE_PROFILE names
# a Cargo profile: the root manifest's `size` or `speed`, or `release`.
# Unset (or `release`) is `cargo build --release`, which is what every
# gate and every headline in docs/results-embedded.md was set on, so no
# number moves until a caller sets it. A named profile is built with its
# `strip` off, because the gates that source this count symbols and
# `strip` changes the file, never `.text`. `firmware_profile_args` prints
# the cargo arguments; scripts/check_stack.sh uses it for `fwq` too.
# FIRMWARE_PROFILE is the name the last firmware_build used.
firmware_profile_args() {
    local p=${FULGURITE_FIRMWARE_PROFILE:-release}
    case $p in
        release) printf '%s\n' "--release" ;;
        *[!a-z0-9-]*) echo "firmware: FULGURITE_FIRMWARE_PROFILE='$p' is not a profile name" >&2; return 1 ;;
        *) printf '%s\n' "--profile $p --config profile.$p.strip=false" ;;
    esac
}

FIRMWARE_TARGET=thumbv7em-none-eabihf
FIRMWARE_BINS="firmware firmware_interactive firmware_bind firmware_cascade"

firmware_build() {
    local json bins="" b prof
    for b in $FIRMWARE_BINS; do bins="$bins --bin $b"; done
    prof=$(firmware_profile_args) || return 1
    FIRMWARE_PROFILE=${FULGURITE_FIRMWARE_PROFILE:-release}
    # shellcheck disable=SC2086
    json=$(cargo build $prof -q -p embedded $bins --features firmware \
        --target "$FIRMWARE_TARGET" --message-format=json) || {
        echo "firmware: cargo build failed" >&2
        return 1
    }
    FIRMWARE_PATHS=$(printf '%s\n' "$json" | python3 -c '
import json, sys
want = sys.argv[1].split()
exe = {}
sheet = None
for line in sys.stdin:
    try:
        m = json.loads(line)
    except ValueError:
        continue
    t = m.get("target", {})
    if m.get("reason") == "compiler-artifact" and t.get("name") in want \
            and "bin" in t.get("kind", []) and m.get("executable"):
        exe[t["name"]] = m["executable"]
    if m.get("reason") == "build-script-executed" and "/fixtures/embedded#" in m.get("package_id", ""):
        sheet = "lss" if "fulgurite_lss_sheet" in m.get("cfgs", []) else "hand"
missing = [w for w in want if w not in exe]
if missing:
    sys.exit("firmware: cargo reported no executable for " + ", ".join(missing))
if sheet is None:
    sys.exit("firmware: cargo reported no build-script record for the embedded fixture, so which SHEET it linked is unknown")
print("@sheet", sheet)
for w in want:
    print(w, exe[w])
' "$FIRMWARE_BINS") || return 1
    FIRMWARE_SHEET=$(printf '%s\n' "$FIRMWARE_PATHS" | awk '$1 == "@sheet" {print $2}')
    FIRMWARE_PATHS=$(printf '%s\n' "$FIRMWARE_PATHS" | awk '$1 != "@sheet"')
    local name path
    while read -r name path; do
        [ -f "$path" ] || { echo "firmware: cargo reported $path, which does not exist" >&2; return 1; }
    done <<<"$FIRMWARE_PATHS"
    FIRMWARE=$(firmware_path firmware)
    export FIRMWARE FIRMWARE_PATHS FIRMWARE_BINS FIRMWARE_SHEET FIRMWARE_PROFILE
}

# The linked binary for one name, from the last firmware_build.
firmware_path() {
    printf '%s\n' "$FIRMWARE_PATHS" | awk -v n="$1" '$1 == n {print $2}'
}

# firmware_build_one NAME [cargo args...] -- build one fixture bin for the
# target (e.g. `fwq`, with `--release` or without for the dev profile) and
# print cargo's path to it. M52/T52.6.
firmware_build_one() {
    local name=$1; shift
    cargo build -q -p embedded --bin "$name" --features firmware \
        --target "$FIRMWARE_TARGET" --message-format=json "$@" | python3 -c '
import json, sys
name = sys.argv[1]
exe = None
for line in sys.stdin:
    try:
        m = json.loads(line)
    except ValueError:
        continue
    t = m.get("target", {})
    if m.get("reason") == "compiler-artifact" and t.get("name") == name and m.get("executable"):
        exe = m["executable"]
if not exe:
    sys.exit("firmware: cargo reported no executable for " + name)
print(exe)
' "$name"
}
