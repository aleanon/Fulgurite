#!/usr/bin/env bash
# firmware_delta.sh BASE [BIN=B ...] [print] -- what one task costs the
# firmware (K4: docs/plan-iced-roadmap.md wrote it, M80/T80.0, at 1,000 B
# on `release`; since D15 of docs/plan-goal-fixes-d06e7bec.md it is 550 B
# on the `size` profile, and docs/results-embedded.md owns the figure).
#
# Builds the gated firmware binaries and the record ones
# (FIRMWARE_BINS and FIRMWARE_RECORD_BINS, scripts/lib/firmware.sh) at BASE, in
# a detached worktree under target/firmware-delta/, and in the work tree,
# then prints `.text` and `.rodata` for each side and the delta. A
# `BIN=B` word bounds that binary's `.text` delta at B bytes and fails by
# name above it. Bounds are per binary: with no `BIN=B` word the default
# is K4's per-task cap, `firmware_interactive=550`, and the other three
# are printed unbounded. `print` never fails: a task that only records
# its growth says so. A binary that is new since BASE has no delta: its
# size is printed, and a bound named for it is refused.
#
# Why this exists: `just firmware-size` only prints, and
# `scripts/check_text.sh` compares the paint-only headline with a 1%
# tolerance -- about 280 B -- so neither can say "this task cost 0 B".
# This is the one comparator the plans cite; none of them adds another.
#
# BOTH SIDES ARE BUILT UNDER ONE PROFILE, AND THE OUTPUT NAMES IT (D15).
# The base used to be built by the BASE commit's own
# scripts/lib/firmware.sh. A base from before 2026-11-18 builds
# `--release` there whatever the environment says, so the comparison
# would have been a `release` base against a `size` work tree: about
# -27,500 B on the interactive firmware, under any bound, for any task.
# So the base is built by THIS tree's functions, in the base worktree,
# under the profile this run uses (FULGURITE_FIRMWARE_PROFILE, default the
# gated `size`); and the profile's definition is passed to that build as
# `--config` words read from THIS tree's root manifest, so a base whose
# manifest has no such profile, or another definition of it, is still
# built the way the work side is. The base cache is keyed by profile.
#
# Arguments are plain words, not `--` flags, because `just` reads
# `NAME=VALUE` as a variable override only before the recipe name, so
# the recipe passes them positionally:
#   just firmware-delta <sha> firmware=0 firmware_interactive=256
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

[ $# -ge 1 ] || { echo "usage: $0 BASE [BIN=B ...] [print]" >&2; exit 2; }
BASE=$1; shift

# shellcheck source=lib/firmware.sh
source scripts/lib/firmware.sh

# The record binaries too (M94, R-h-close-27): a change that grows only
# what `firmware_data` links read +0 on all six gated lines and was never
# shown. They are printed like the rest and take a bound like the rest.
FIRMWARE_BINS="$FIRMWARE_BINS $FIRMWARE_RECORD_BINS"

# K4, on the gated profile. docs/results-embedded.md ("The size profile
# is the gated one") has the arithmetic: 1,000 B scaled by the size ratio.
K4=550
PROFILE=${FULGURITE_FIRMWARE_PROFILE:-$FIRMWARE_GATED_PROFILE}
if [ "$PROFILE" != "$FIRMWARE_GATED_PROFILE" ]; then
    echo "firmware-delta: profile '$PROFILE' is not the gated one ('$FIRMWARE_GATED_PROFILE'); K4's $K4 B was set on that, so this run is a record" >&2
fi

# The profile's definition, as `--config` words for the base build.
# `release` is Cargo's own and needs none. Values are scalars (a profile
# table's `package.*` overrides would need more, and neither shipped
# profile has any: refused by name if one appears). `strip` is left out:
# firmware_profile_args turns it off on both sides.
profile_config() {
    [ "$PROFILE" = release ] && return 0
    python3 - "$PROFILE" <<'PY'
import sys, tomllib
p = sys.argv[1]
t = tomllib.load(open("Cargo.toml", "rb")).get("profile", {}).get(p)
if t is None:
    sys.exit(f"firmware-delta: no [profile.{p}] in this tree's Cargo.toml")
out = []
for k, v in t.items():
    if k == "strip":
        continue
    if isinstance(v, bool):
        v = "true" if v else "false"
    elif isinstance(v, int):
        v = str(v)
    elif isinstance(v, str):
        v = '"' + v + '"'
    else:
        sys.exit(f"firmware-delta: [profile.{p}].{k} is not a scalar; teach profile_config about it")
    out.append(f"--config profile.{p}.{k}={v}")
print(" ".join(out))
PY
}
PROFILE_CONFIG=$(profile_config) || exit 1

declare -A BOUND=()
PRINT_ONLY=0
for w in "$@"; do
    case $w in
        print) PRINT_ONLY=1 ;;
        *=*)
            b=${w%%=*}; v=${w#*=}
            case " $FIRMWARE_BINS " in *" $b "*) ;; *)
                echo "firmware-delta: unknown binary '$b' (known: $FIRMWARE_BINS)" >&2; exit 2 ;;
            esac
            [[ $v =~ ^[0-9]+$ ]] || { echo "firmware-delta: bound for $b is not a byte count: '$v'" >&2; exit 2; }
            BOUND[$b]=$v ;;
        *) echo "firmware-delta: unknown argument '$w'" >&2; exit 2 ;;
    esac
done
if [ "$PRINT_ONLY" -eq 0 ] && [ ${#BOUND[@]} -eq 0 ]; then
    BOUND[firmware_interactive]=$K4
fi

SHA=$(git rev-parse --verify -q "$BASE^{commit}") || {
    echo "firmware-delta: '$BASE' is not a commit" >&2; exit 2; }

# sections NAME_PATHS -- "name text rodata" per binary, from the last build.
sections() {
    local name path
    while read -r name path; do
        size -A "$path" | awk -v n="$name" '
            $1 == ".text" {t = $2} $1 == ".rodata" {r = $2}
            END {print n, t + 0, r + 0}'
    done <<<"$FIRMWARE_PATHS"
}

# The base side, built once per commit and kept: a worktree at BASE with
# its own target dir, so the work tree's incremental build is untouched.
#
# ITS OWN TARGET DIR IS FORCED (M91, R-l-33). The base build used to
# inherit the caller's CARGO_TARGET_DIR. With that absolute (or a
# `[build] target-dir` in a config file) both sides wrote the same paths,
# and two things went wrong at once:
#   - `.fwd-paths` recorded the shared paths, so every later run read the
#     work tree's last build as "base" and printed +0;
#   - cargo keys a path package by its place in the workspace, so the two
#     checkouts shared one fingerprint, and the work build after a base
#     build was "fresh" and not rebuilt at all.
# So the base builds under `$WT/target`, whatever the environment says
# (the variable outranks a config file), and a cache whose recorded paths
# are not inside the base worktree is not a cache: it is rebuilt.
WT=target/firmware-delta/$SHA
WT_ABS=$PWD/$WT
# The cache is keyed by profile and by its definition: a base built under
# another profile, or before the definition changed, is not this run's
# base. (The pre-D15 names, `.fwd-paths` and `.fwd-built`, are left
# unread.)
# And by the binaries it built: a base cached before a binary joined the
# list has no copy of it.
KEY=$PROFILE-$(printf '%s|%s' "$PROFILE_CONFIG" "$FIRMWARE_BINS" | sha256sum | cut -c1-12)
PATHS_F=.fwd-paths-$KEY
BUILT_F=.fwd-built-$KEY
base_paths_inside() {
    [ -s "$WT/$PATHS_F" ] || return 1
    local name path
    while read -r name path; do
        case $path in "$WT_ABS"/target/*) ;; *) return 1 ;; esac
    done < "$WT/$PATHS_F"
}
if [ -f "$WT/$BUILT_F" ] && ! base_paths_inside; then
    echo "firmware-delta: the cached base at ${SHA:0:12} recorded binaries outside its own worktree; rebuilding it" >&2
    rm -f "${WT:?}/${BUILT_F:?}"
fi
if [ ! -f "$WT/$BUILT_F" ]; then
    if [ ! -d "$WT" ]; then
        mkdir -p target/firmware-delta
        git worktree add -q --detach "$WT" "$SHA" || {
            echo "firmware-delta: cannot create a worktree at $SHA" >&2; exit 1; }
    fi
    # THIS tree's firmware_build (already sourced), not the base's: see
    # the header. The base may predate a binary this tree builds, so it
    # is asked only for the ones it has a source for. The profile's
    # `--config` words reach cargo through firmware_profile_args, which
    # the subshell wraps to append them.
    (cd "$WT" && export CARGO_TARGET_DIR="$WT_ABS/target" FULGURITE_FIRMWARE_PROFILE="$PROFILE" \
        && bins="" && for b in $FIRMWARE_BINS; do
               [ ! -f "fixtures/embedded/src/bin/$b.rs" ] || bins="$bins $b"; done \
        && FIRMWARE_BINS=${bins# } \
        && eval "$(declare -f firmware_profile_args | sed '1s/firmware_profile_args/_fwd_profile_args/')" \
        && firmware_profile_args() { local a; a=$(_fwd_profile_args "$@") || return 1; printf '%s\n' "$a $PROFILE_CONFIG"; } \
        && firmware_build \
        && printf '%s\n' "$FIRMWARE_PATHS" > "$PATHS_F") || {
        echo "firmware-delta: the firmware does not build at $SHA under profile '$PROFILE'" >&2; exit 1; }
    base_paths_inside || {
        echo "firmware-delta: the base build at ${SHA:0:12} put its binaries outside $WT/target:" >&2
        sed 's/^/    /' "$WT/$PATHS_F" >&2
        exit 1; }
    touch "$WT/$BUILT_F"
fi
FIRMWARE_PATHS=$(cat "$WT/$PATHS_F")
# The base really is PROFILE's: cargo names the profile's directory in
# every path it reports (`release` for `--release`). Checked on a cached
# base too.
profile_dir_of() {  # SIDE -- every path in FIRMWARE_PATHS is under PROFILE's directory
    local path
    while read -r _ path; do
        case $path in */"$FIRMWARE_TARGET/$PROFILE"/*) ;; *)
            echo "firmware-delta: the $1 binary $path is not under $FIRMWARE_TARGET/$PROFILE -- the two sides would be different profiles" >&2
            return 1 ;;
        esac
    done <<<"$FIRMWARE_PATHS"
}
profile_dir_of base || exit 1
# The base worktree may predate a binary this tree builds; read what it has.
base=$(sections)

FULGURITE_FIRMWARE_PROFILE=$PROFILE firmware_build || exit 1
profile_dir_of work || exit 1
# The work side must not be the base side's files (R-l-33): were they the
# same path, the delta would be a binary against itself.
while read -r _ wpath; do
    case $wpath in "$WT_ABS"/*)
        echo "firmware-delta: the work tree built into the base worktree ($wpath)" >&2; exit 1 ;;
    esac
done <<<"$FIRMWARE_PATHS"
work=$(sections)

rc=0
echo "firmware-delta: profile '$PROFILE' on both sides; base ${SHA:0:12}, work tree $(git rev-parse --short HEAD)$(git diff --quiet HEAD -- . || echo '+dirty')"
for name in $FIRMWARE_BINS; do
    read -r _ bt br <<<"$(printf '%s\n' "$base" | awk -v n="$name" '$1 == n')"
    read -r _ wt wr <<<"$(printf '%s\n' "$work" | awk -v n="$name" '$1 == n')"
    # A binary the base has no source for is NEW in this task (the base
    # build above asked only for what it had): there is no delta to
    # print, so its size is, and a bound named for it fails -- a bound
    # with nothing to compare against would pass anything. A binary the
    # work side lost is still an error.
    if [ -z "${bt:-}" ] && [ -n "${wt:-}" ] && ! git cat-file -e "$SHA:fixtures/embedded/src/bin/$name.rs" 2>/dev/null; then
        if [ -n "${BOUND[$name]:-}" ] && [ "$PRINT_ONLY" -eq 0 ]; then
            echo "firmware-delta: $name: new since ${SHA:0:12}, so its ${BOUND[$name]} B bound has no base to judge against" >&2
            rc=1
        else
            printf 'firmware-delta: %-22s .text %6s -> %6d (new: no base)  .rodata %6s -> %6d\n' "$name" "-" "$wt" "-" "$wr"
        fi
        bt=; wt=; continue
    fi
    if [ -z "${bt:-}" ] || [ -z "${wt:-}" ]; then
        echo "firmware-delta: $name: missing on one side (base '${bt:-}', work '${wt:-}')" >&2
        rc=1; continue
    fi
    dt=$((wt - bt)); dr=$((wr - br))
    bound=${BOUND[$name]:-}
    line=$(printf '%-22s .text %6d -> %6d (%+d)  .rodata %6d -> %6d (%+d)' \
        "$name" "$bt" "$wt" "$dt" "$br" "$wr" "$dr")
    if [ -n "$bound" ] && [ "$PRINT_ONLY" -eq 0 ]; then
        if [ "$dt" -gt "$bound" ]; then
            echo "firmware-delta: $line  bound $bound -- FAIL: $name grew $dt B, over its $bound B bound" >&2
            rc=1
        else
            echo "firmware-delta: $line  bound $bound"
        fi
    else
        echo "firmware-delta: $line  (unbounded)"
    fi
    bt=; wt=
done
exit $rc
