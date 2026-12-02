# Build the embedded fixture's firmwares and say where cargo put them
# (M43/T43.4; four binaries since M52/T52.1, five since M92/T92.31, six
# since M92/T92.43). Sourced by
# scripts/check_text.sh and scripts/check_bss.sh.
#
#   source scripts/lib/firmware.sh
#   firmware_build || exit 1
#   # FIRMWARE          the paint-only binary (`firmware`)
#   # FIRMWARE_BINS     every gated binary's name, paint-only first
#   # firmware_path N   the linked binary for name N
#   # FIRMWARE_SHEET    `lss` or `hand`: which `SHEET` the build linked
#   # FIRMWARE_PROFILE  the Cargo profile it was built under
#   firmware_names_build || exit 1
#   # firmware_names_path N   the same binary under `release`, for names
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
# WHY SIX (four from M52/T52.1, R11-F4). `firmware` lays out and paints
# one frame. It never dispatches, binds or cascades, so M29 and M33 grew
# all three with every gate green. The next three link what a device does
# (fixtures/embedded/src/bin/, and docs/results-embedded.md for what each
# costs). The fifth, `firmware_timer` (M92/T92.31), links a timer and its
# delivery path, which the other four must not. The sixth,
# `firmware_partial` (M92/T92.43), updates a panel in part: `Recording`
# over `Streaming` and the device canvas, which no other gated binary
# links (R-g-emb-4). One cargo call builds all six.
#
# WHICH SHEET (M91/T91.45, R-scripts-gates-8). The fixture's build.rs
# sets `cfg(fulgurite_lss_sheet)` when FULGURITE_SHEET=lss, and that cfg
# is what makes `SHEET` an `include_lss!`. Cargo reports the cfgs a build
# script set in its `build-script-executed` record, fresh build or cached,
# so FIRMWARE_SHEET is read from there: from cargo's account of the build
# and not from the binary, whose `.text` and `.rodata` K1 compares and a
# marker would change. No record for the fixture is an error, not `hand`.

# WHICH PROFILE (M92/T92.2, R-g-emb-9; the gated one since D15).
# FULGURITE_FIRMWARE_PROFILE names a Cargo profile: the root manifest's
# `size` or `speed`, or `release`. **Unset is FIRMWARE_GATED_PROFILE,
# `size`**: from M92's group 1 on, the ceiling, K4, the headline and
# `just stack` judge on the profile a device ships (D15,
# docs/plan-goal-fixes-d06e7bec.md §4; docs/results-embedded.md owns the
# budget and the figures). Through group 0 unset meant `--release`, and
# every record before 2026-11-18 is on that profile. A named profile is
# built with its `strip` off, because the gates that source this count
# symbols and `strip` changes the file, never `.text`.
# `firmware_profile_args [PROFILE]` prints the cargo arguments;
# scripts/check_stack.sh uses it for `fwq` too. FIRMWARE_PROFILE is the
# name the last firmware_build used.
#
# WHY THERE IS A NAMES BUILD (D15). The gated profile is fat LTO in one
# codegen unit, and LTO inlines by its own judgement: under `size` the
# interactive firmware holds 0 `cascade_range` symbols and the bind-only
# one 0 bytes of `fulgurite::bind::`, with the code present (the
# binaries differ by its bytes). So a NAME cannot be read from the gated
# binary -- a count of 0 there means "inlined" as easily as "absent",
# which is the setup-silently-did-not-happen shape with the sign flipped.
# `firmware_names_build` links the same sources and features under
# `release` (opt-level 3, no LTO, where a function reached from two
# crates keeps its symbol), and the gates read from it what a symbol
# table can say: that the code a binary exists to price is linked, and
# that a forbidden class is absent. BYTES are read from the gated binary
# only. A forbidden class is counted in both, since a hit in either is a
# hit. One class exists on the names build alone: under `size` the
# fixture's panic handler ignores its argument and the linker drops all
# panic formatting, so float formatting reads 0 there whatever the code
# does (docs/results-embedded.md, "The size profile is the gated one").
# The names build is also the opt-level 3 row the results doc keeps as a
# record. With FULGURITE_FIRMWARE_PROFILE=release the two are one build.
FIRMWARE_GATED_PROFILE=size
FIRMWARE_NAMES_PROFILE=release

firmware_profile_args() {
    local p=${1:-${FULGURITE_FIRMWARE_PROFILE:-$FIRMWARE_GATED_PROFILE}}
    case $p in
        release) printf '%s\n' "--release" ;;
        *[!a-z0-9-]*) echo "firmware: FULGURITE_FIRMWARE_PROFILE='$p' is not a profile name" >&2; return 1 ;;
        *) printf '%s\n' "--profile $p --config profile.$p.strip=false" ;;
    esac
}

FIRMWARE_TARGET=thumbv7em-none-eabihf
# `firmware_timer` since M92/T92.31: the one binary that links deferred
# work (a timer, an outbox, `App::now`). The gates that walk this list
# judge it as they judge the others; scripts/check_text.sh inverts one
# bound for it (task symbols: at least 1, where the other four have 0).
# `firmware_partial` since M92/T92.43: a partial update on a panel with no
# framebuffer, judged by the same ceiling.
FIRMWARE_BINS="firmware firmware_interactive firmware_bind firmware_cascade firmware_timer firmware_partial"
# The record binaries: linked by `just thumb` and sized in
# docs/results-embedded.md, but judged by none of the gates that walk
# FIRMWARE_BINS (no ceiling, no headline, no `.bss` rule). Only
# scripts/firmware_delta.sh builds them beside the gated six, so a task
# that grows only what they link is priced (M94, R-h-close-27:
# `firmware_data` is the one binary that links `Tree`, `Pagination` and
# `RangeSlider`, and a change to those read +0 on every line).
FIRMWARE_RECORD_BINS="firmware_data"

# _firmware_cargo PROFILE -- build every gated binary under PROFILE and
# print `@sheet <lss|hand>` and then `<name> <path>` per binary, as cargo
# reports them. Every path is checked to exist.
_firmware_cargo() {
    local json bins="" b prof out name path
    for b in $FIRMWARE_BINS; do bins="$bins --bin $b"; done
    prof=$(firmware_profile_args "$1") || return 1
    # shellcheck disable=SC2086
    json=$(cargo build $prof -q -p embedded $bins --features firmware \
        --target "$FIRMWARE_TARGET" --message-format=json) || {
        echo "firmware: cargo build failed (profile $1)" >&2
        return 1
    }
    out=$(printf '%s\n' "$json" | python3 -c '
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
    while read -r name path; do
        [ "$name" = "@sheet" ] && continue
        [ -f "$path" ] || { echo "firmware: cargo reported $path, which does not exist" >&2; return 1; }
    done <<<"$out"
    printf '%s\n' "$out"
}

firmware_build() {
    local out
    FIRMWARE_PROFILE=${FULGURITE_FIRMWARE_PROFILE:-$FIRMWARE_GATED_PROFILE}
    out=$(_firmware_cargo "$FIRMWARE_PROFILE") || return 1
    FIRMWARE_SHEET=$(printf '%s\n' "$out" | awk '$1 == "@sheet" {print $2}')
    FIRMWARE_PATHS=$(printf '%s\n' "$out" | awk '$1 != "@sheet"')
    FIRMWARE=$(firmware_path firmware)
    export FIRMWARE FIRMWARE_PATHS FIRMWARE_BINS FIRMWARE_SHEET FIRMWARE_PROFILE
}

# The names build (above): the same binaries under FIRMWARE_NAMES_PROFILE.
# FIRMWARE_NAMES_SHEET is the sheet IT linked, which a caller comparing
# sheets must check as it checks FIRMWARE_SHEET.
firmware_names_build() {
    local out
    out=$(_firmware_cargo "$FIRMWARE_NAMES_PROFILE") || return 1
    FIRMWARE_NAMES_SHEET=$(printf '%s\n' "$out" | awk '$1 == "@sheet" {print $2}')
    FIRMWARE_NAMES_PATHS=$(printf '%s\n' "$out" | awk '$1 != "@sheet"')
    export FIRMWARE_NAMES_PATHS FIRMWARE_NAMES_SHEET FIRMWARE_NAMES_PROFILE
}

# The names build's binary for one name, from the last firmware_names_build.
firmware_names_path() {
    printf '%s\n' "$FIRMWARE_NAMES_PATHS" | awk -v n="$1" '$1 == n {print $2}'
}

# The linked binary for one name, from the last firmware_build.
firmware_path() {
    printf '%s\n' "$FIRMWARE_PATHS" | awk -v n="$1" '$1 == n {print $2}'
}

# firmware_build_one NAME [cargo args...] -- build one fixture bin for the
# target (e.g. `fwq`, with `firmware_profile_args`' words, or none for the dev profile) and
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
