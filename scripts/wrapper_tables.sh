#!/usr/bin/env bash
# `just wrapper-tables`: what a hand-written wrapper's tables cost a flash
# image, MEASURED -- M92/T92.91 (docs/plan-goal-fixes-d06e7bec.md;
# R-g-trait-1; docs/results-embedded.md, "Wrapper tables", owns the
# figures).
#
# A wrapper (`ScrollView<W>`, `Card<W>`, `Glass<W>`, ...) builds its node
# table and its seed table from its content's inside a generic impl, where
# an array cannot be sized from the content's NODE_COUNT. So it builds
# them in arrays of a fixed length (256 for most) and slices the used
# prefix off. Published as they stood, those slices kept the whole array
# in the binary wherever a pass read them. No firmware held a wrapper, so
# no gate saw it.
#
# Five binaries of fixtures/embedded (src/bin/firmware_wrap_*.rs), each
# the paint-only firmware's tree, cascaded and painted once:
#
#   none         the control: the tree and two bare labels
#   root_generic the control as a GENERIC derived struct (item 4 below)
#   field        those labels in a ScrollView and on a Card, as FIELDS of
#                a derived struct
#   root_scroll  the control inside a ScrollView that is the tree
#   root_card    the control on a Card that is the tree
#
# WHAT IS HELD, on the gated `size` profile, each figure beside its bound:
#
#   1. A ROOT wrapper adds at most twice its own entries to `.rodata`
#      over the control: 2 x entries x (NodeDesc + Seed). A root's tables
#      are what the cascade reads, so this is where the padding showed:
#      about 12,600 B for a 15-entry table before T92.91, and FAILS again
#      if `fulgurite::widget::Fitted` hands the padded slices back.
#   2. Two FIELD wrappers add at most twice their four entries. A field's
#      table is spliced into its parent's exact one at compile time and
#      nothing reads the wrapper's own, so this row never paid the
#      padding and cannot show it: it is here as the record of the common
#      case, and so a change that makes a field pay is seen.
#   3. The setup: every binary's `.rodata` was read, and each root binary
#      is larger than the control (it holds one more entry and the
#      wrapper's own data), so the comparison is of four different trees.
#
#   4. A GENERIC DERIVED struct as the root adds at most K4 (550 B) over
#      the control -- M92/T92.98 (R-g-api-2). `root_generic` is the
#      control's tree, node for node, as `WrapGeneric<Ui>`. A generic
#      struct's tables cannot be exact arrays, so the derive builds them
#      padded (256 entries) and publishes them through `Fitted`. The bound
#      is T92.98's kill: padding per generic instantiation over K4. FAILS
#      at about 12,600 B if the derive publishes its padded slices.
#
# The entry size and the entry count are asserted by the fixture on the
# target (`WRAP_ENTRY_BYTES`, `WRAP_ROOT_ENTRIES`), so the figures below
# cannot drift from the types.
#
# Then, as a RECORD and not a gate: the same on the host, from
# fixtures/binsize's `wrap_none`, `wrap_field` and `wrap_row` (a wrapper
# as a repeater's row template, the other place its own tables are read).
#
# WRAPPER_TABLES_FACTOR overrides the 2, for showing the check both ways.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

./scripts/probe.sh thumb || exit $?
# shellcheck source=lib/firmware.sh
source scripts/lib/firmware.sh

ENTRY=52            # NodeDesc 32 + Seed 20 on thumbv7em; the fixture asserts it
ROOT_ENTRIES=15     # a root wrapper and the control's 14; the fixture asserts it
FIELD_ENTRIES=4     # two wrappers of one label each
FACTOR=${WRAPPER_TABLES_FACTOR:-2}
rc=0
fail() { echo "wrapper-tables: FAIL -- $*" >&2; rc=1; }

PROFILE=${FULGURITE_FIRMWARE_PROFILE:-$FIRMWARE_GATED_PROFILE}
prof=$(firmware_profile_args) || exit 1
rodata_of() { size -A "$1" | awk '$1 == ".rodata" {print $2}'; }

declare -A RO
for b in none field root_scroll root_card root_generic; do
    # shellcheck disable=SC2086
    bin=$(firmware_build_one "firmware_wrap_$b" $prof) || exit 1
    RO[$b]=$(rodata_of "$bin")
    [ -n "${RO[$b]}" ] || { echo "wrapper-tables: could not read .rodata from $bin" >&2; exit 1; }
done
echo "wrapper-tables: profile $PROFILE, .rodata: control ${RO[none]} B, two field wrappers ${RO[field]} B, ScrollView root ${RO[root_scroll]} B, Card root ${RO[root_card]} B"

root_bound=$((FACTOR * ROOT_ENTRIES * ENTRY))
for b in root_scroll root_card; do
    d=$((RO[$b] - RO[none]))
    echo "wrapper-tables: $b: +$d B over the control for a table of $ROOT_ENTRIES entries ($((ROOT_ENTRIES * ENTRY)) B; bound $FACTOR x = $root_bound B)"
    [ "$d" -gt 0 ] || fail "setup: $b is no larger than the control, so it is not a different tree"
    [ "$d" -le "$root_bound" ] || fail "$b pays $d B for $((ROOT_ENTRIES * ENTRY)) B of entries: its padded tables are in the image"
done

# T92.98: a generic derived root against the same tree derived concrete.
GENERIC_BOUND=${WRAPPER_TABLES_GENERIC_BOUND:-550}   # K4 on the size profile
d=$((RO[root_generic] - RO[none]))
echo "wrapper-tables: root_generic: $d B over the control for the same $((ROOT_ENTRIES - 1)) entries built padded and published fitted (bound $GENERIC_BOUND B, K4)"
[ "$d" -le "$GENERIC_BOUND" ] || fail "a generic derived root pays $d B over its concrete twin: its padded tables are in the image"
[ "$d" -ge -64 ] || fail "setup: root_generic is $d B under the control, so it is not the control's tree"

field_bound=$((FACTOR * FIELD_ENTRIES * ENTRY))
d=$((RO[field] - RO[none]))
echo "wrapper-tables: field: +$d B over the control for two wrappers of 2 entries each ($((FIELD_ENTRIES * ENTRY)) B; bound $FACTOR x = $field_bound B)"
[ "$d" -le "$field_bound" ] || fail "two field wrappers pay $d B: a wrapper's own table is in the image where its parent's should be"

# The host, as a record.
if cargo build -q --release -p binsize --bin wrap_none --bin wrap_field --bin wrap_row; then
    tdir=$(cargo metadata --format-version 1 --no-deps 2>/dev/null | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
    host() { size -A "$tdir/release/$1" 2>/dev/null | awk '$1 == ".rodata" {r = $2} $1 == ".data.rel.ro" {d = $2} END {print r + 0, d + 0}'; }
    read -r n_ro n_rel <<<"$(host wrap_none)"
    for v in field row; do
        read -r ro rel <<<"$(host "wrap_$v")"
        echo "wrapper-tables: host (record, not gated): two wrappers as $v: .rodata +$((ro - n_ro)) B, .data.rel.ro +$((rel - n_rel)) B over the control"
    done
else
    fail "the host probes (fixtures/binsize wrap_*) did not build"
fi

[ "$rc" -eq 0 ] && echo "wrapper-tables: ok"
exit "$rc"
