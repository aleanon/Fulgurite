#!/usr/bin/env bash
# The embedded firmwares' `.text` must stay under 46 KB on the `size`
# profile, 9.0% of the T13.0 part's flash (D15 of
# docs/plan-goal-fixes-d06e7bec.md, 2026-11-18: the profile a device
# ships, and the ceiling that keeps the headroom the 80 KB one had on
# Cargo's default release; before it, M13/T13.9's 64 KB and D5's 80 KB
# of docs/plan-iced-roadmap.md, both on `release`) -- and, since
# M52/T52.1, for FOUR binaries (five since M92/T92.31, with the timer firmware;
# six since M92/T92.43, with the partial-update firmware),
# each asserting before its number is read that the code it exists to
# price is linked (scripts/lib/firmware.sh says why each). All of them share
# the one ceiling: an application that handles input is the ordinary
# case, not a larger product (docs/plan-embedded-footprint.md §2.5). And three symbol classes are
# forbidden outright, bound 0, per binary -- float formatting and soft
# `f64` (M52/T52.2), because the ceiling absorbed both regressions, and a
# `str` slice's panic message (M92/T92.40).
#
# **The number was written down on 2026-09-05 and nothing checked it.**
# `docs/results-embedded.md` stated `<= 64 KB` as a gate and recorded
# 20,524 B against it; by 2026-09-10 the linked firmware was 22,458 B and
# the doc still said 20,524. A 9.4% drift, invisible, because a threshold
# in prose is not a threshold that was checked -- the same lesson
# `tests/banded.rs` taught the same week, and `AGENT.md` now records
# both.
#
# So this asserts the ceiling AND prints the measurement beside it, per
# `AGENT.md`: a gate that prints only "pass" cannot show a reader that
# the margin is closing.
#
# M43/T43.4, two more things:
#   * the binary is the one cargo reports having built
#     (scripts/lib/firmware.sh), so CARGO_TARGET_DIR cannot leave this
#     judging a stale ./target (R11-F6);
#   * the measurement is compared with the HEADLINE of
#     docs/results-embedded.md, and a delta above 1% fails (R17-F13).
#     Numbers are stated once, in the results doc -- and a headline a
#     milestone behind the firmware is how this doc was caught stale three
#     times. 1% lets a toolchain bump through and stops a milestone.
#
# D15, TWO BUILDS (scripts/lib/firmware.sh, "WHY THERE IS A NAMES
# BUILD"). Every BYTE here -- the ceiling, the headline, the cascade
# delta -- is read from the gated binary, `size`. Every NAME is read from
# the `release` build of the same sources, because fat LTO inlines what
# the preconditions look for and a 0 on the gated binary cannot tell
# "inlined" from "absent". The forbidden classes are counted in both. The
# binding's own bytes are a sum over named symbols, so they are a
# names-build quantity and say so. The names build's `.text` is printed
# per binary as the opt-level 3 row: a record, which no bound reads.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

DOC=docs/results-embedded.md
TOLERANCE_PCT=1
# 46 KB on the `size` profile: 9.0% of the T13.0 device's 512 KB flash
# (D15; docs/results-embedded.md, "The size profile is the gated one",
# has the arithmetic). Raising it is a re-budget and belongs in that doc
# with the argument -- so the unset default is checked against its budget
# row below, and the script and the doc cannot become two copies of one
# number.
CEILING_DEFAULT=47104
CEILING=${FULGURITE_TEXT_CEILING:-$CEILING_DEFAULT}

# shellcheck source=lib/firmware.sh
source scripts/lib/firmware.sh
firmware_build || exit 1
firmware_names_build || exit 1
echo "text: bytes from the '$FIRMWARE_PROFILE' build (gated), names from the '$FIRMWARE_NAMES_PROFILE' build"

rc=0
fail() { echo "text: $*" >&2; rc=1; }
MEASURED=""; RODATA=""; FLASH=""

# **The default agrees with the budget row** (M80/T80.0). Read the
# `Framework .text` threshold from the doc's budget table and compare it
# with CEILING_DEFAULT, by name, with both numbers printed. An override
# (`FULGURITE_TEXT_CEILING`) changes the comparison below, not the budget, so
# it skips this check -- which is about the default.
row=$(python3 - "$DOC" <<'PY'
import re, sys
m = re.search(r"^\| Framework `\.text` \| \*\*≤ ([0-9]+) KB\*\*", open(sys.argv[1]).read(), re.M)
print(int(m.group(1)) * 1024 if m else "")
PY
)
if [ -z "${FULGURITE_TEXT_CEILING:-}" ]; then
    if [ -z "$row" ]; then
        fail "ceiling: no 'Framework .text' budget row in $DOC"
    elif [ "$row" -ne "$CEILING_DEFAULT" ]; then
        fail "ceiling: the default $CEILING_DEFAULT B disagrees with $DOC's budget row ($row B) -- re-budget both together"
    else
        echo "text: ceiling $CEILING_DEFAULT B, the same as $DOC's budget row ($row B)"
    fi
fi

# count PATTERN -- symbols of the current binary's NAMES build matching a
# literal; count_gated, of the gated binary.
count() { printf '%s\n' "$NM" | grep -cF -- "$1" || true; }
count_gated() { printf '%s\n' "$NM_GATED" | grep -cF -- "$1" || true; }
# count_re WHICH REGEX -- the same by extended regex, WHICH = names|gated.
count_re() {
    if [ "$1" = names ]; then printf '%s\n' "$NM"; else printf '%s\n' "$NM_GATED"; fi | grep -cE -- "$2" || true
}

# **Preconditions, M52/T52.1**: a binary exists to price some code, so that
# code must be linked before its number is read -- the Toggle check's rule
# (below), applied to input, binding and the cascade. Checked by symbol,
# because an optimisation that removed the dispatch a binary was built to
# price would leave a smaller, greener number and nothing else. Read on
# the names build (D15): with the dispatch calls deleted from the
# interactive fixture both builds lose them (the gated `.text` falls from
# 36,992 B to 21,810 B), but only the names build is certain to hold the
# symbol when they are there.
PRE_firmware=''
PRE_firmware_interactive='pass::dispatch on_event cascade_range update_marked'
PRE_firmware_bind='update_marked'
PRE_firmware_cascade='cascade_range'
# The timer firmware's precondition is the task-symbol floor below.
PRE_firmware_timer=''
# M92/T92.43 (R-g-emb-4): the partial-update firmware exists to price
# retention on a device -- `Recording` observing into `Streaming` -- and
# the device canvas it draws the damage with. No other gated binary links
# any of the three. `Streaming`'s own methods are inlined into
# `Recording`'s on the names build, so its comparison, `retain::Diffing`
# (which only `Streaming` uses below `alloc`), is what is counted.
PRE_firmware_partial='retain::Recording retain::Diffing fulgurite_device::Band'

# **What a binary must NOT link**, bound 0 (M52/T52.1). Each is a finding
# of docs/plan-embedded-footprint.md, committed red with an XFAIL naming
# the task that turns it green; an XFAIL whose count is already 0 fails,
# so the marker cannot outlive the fix.
#   bind-only hit-tests and dispatches nothing, so a `Node>::hit` or an
#   `on_event` is the vtable `bind::node_of`'s `&dyn Node` reached
#   (F-NEW-2; green since T52.5, which made the walk static);
#   cascade-only dispatches nothing, so an `on_event` or a `hit` is the
#   vtable the arena loop's `node_mut` reaches (R12-F4; green since T52.4,
#   which gates that loop on `alloc`).
# And the cascade-only binary's `.text` must sit within CASCADE_DELTA of
# the paint-only one: a three-rule sheet costs the cascade, not a vtable.
# Gated bytes: 1,966 B on `size` at D15 (2,192 B on `release`, where the
# bound was 3,072). With the arena loop's vtable linked -- the alloc-tier
# record at the bottom -- the same delta is 13,460 B.
CASCADE_DELTA=2304
# The binding's own code in the bind-only binary -- `fulgurite::bind::`,
# `update_marked` and `TextTarget` symbols, summed -- must stay within
# BIND_OWN. NOT the whole-binary delta against the paint-only firmware,
# which the plan first named: that binary holds a different tree (one
# more label) and runs a second frame, and 2.2 KB of its 3.5 KB delta is
# that (docs/plan-embedded-footprint.md §6, T52.5). The delta is printed
# beside it as a record. A NAMES-BUILD quantity (D15): on the gated
# binary LTO inlines all of it and the sum is 0 B. 778 B at D15; the
# bound was 1,024 B.
BIND_OWN=896
# A text field's desktop editing is `fulgurite-widgets`' `editing`
# feature, which only `alloc` implies (M92/T92.44, R-g-emb-7): the two
# firmwares with a `TextInput` link none of word movement, the double
# click's word or the paste filter. With the feature asked for, 4,112 B
# of them came back on the names build (docs/results-embedded.md, "What
# a small tree pays for").
FORBID_firmware_interactive='edit::word_at edit::next_word edit::prev_word edit::printable'
FORBID_firmware_partial='edit::word_at edit::next_word edit::prev_word edit::printable'
FORBID_firmware_bind='Node>::hit on_event'
FORBID_firmware_cascade='on_event Node>::hit'

for name in $FIRMWARE_BINS; do
BIN=$(firmware_path "$name")
NAMES_BIN=$(firmware_names_path "$name")
[ -n "$NAMES_BIN" ] || { fail "$name: no names build"; continue; }
if ! NM_GATED=$(nm -C "$BIN" 2>&1); then
    fail "nm failed on $BIN"; continue
fi
if ! NM=$(nm -C "$NAMES_BIN" 2>&1); then
    fail "nm failed on $NAMES_BIN"; continue
fi

# The widgets a measurement is meant to judge must be IN the binary it
# measures (M25/T25.1). `Toggle` is generic: if the fixture's tree stops
# holding one, its code is never instantiated, `.text` cannot see it, and
# a threshold on a Toggle change passes whatever the change costs -- the
# setup-silently-did-not-happen shape AGENT.md records. Checked before
# the number is read, so the number cannot be quoted without it.
toggles=$(count 'toggle::Toggle')
if [ "${toggles:-0}" -eq 0 ]; then
  fail "$name: no Toggle code is linked into $NAMES_BIN"
  echo "" >&2
  echo "fixtures/embedded's tree must hold a CheckBox, a Radio and a Switch," >&2
  echo "or a .text threshold on toggle work measures nothing (docs/plan-appearance.md T25.1)." >&2
  continue
fi

pre_var="PRE_$name"; pre_line=""; pre_ok=1
for pat in ${!pre_var}; do
    n=$(count "$pat")
    pre_line="$pre_line, $n $pat"
    if [ "$n" -eq 0 ]; then
        fail "$name: 0 $pat symbols linked in the $FIRMWARE_NAMES_PROFILE build -- this binary exists to price that code, so its .text measures nothing without it"
        pre_ok=0
    fi
done
[ "$pre_ok" -eq 1 ] || continue

# M28/T28.7: **no deferred-work code reaches a firmware that asks for
# none.**
#
# `.text` is deliberately NOT the measure here: an application without a
# timer links none of it, so that number cannot say whether one arrived --
# a bound computed from the wrong quantity, which is the shape AGENT.md
# records twice. The falsifiable form of the same claim is the symbol
# count, and zero is a bound an addition can actually cross.
#
# COUNTED BY TYPE since M92/T92.31, not by module. `Timers`, `Outbox` and
# `Subs` were in `fulgurite::spawn`, which is `std`'s, and the pattern was
# that module's name. T92.31 moved them to an ungated module so a firmware
# can have a timer -- and a pattern that named the old module would have
# gone on printing "0 task symbols (bound 0)" for a firmware that now
# links them: a gate that no longer reads what it protects. So the
# pattern names the three tables, sized or erased (`Timers<N>` and
# `AnyTimers`, M92/T92.36), and the module they live in now, whose free
# functions carry no type name, plus the inbox and the spawner, which
# stay `std`'s.
#
# Two bounds, per binary:
#   0 on a binary whose application declares no timer and no outbox (the
#     first four) -- an unused table must cost them nothing;
#   AT LEAST 1 on `firmware_timer`, read on the names build -- it exists
#     to price this code, so a 0 there is the setup that did not happen
#     (the gated build inlines all of it and may show none).
#
# Printed beside its bound like the Toggle count above, so a run that
# reports it is showing the quantity rather than asserting a pass.
TASKS_RE='fulgurite::(inbox|spawn|deferred)::|(^|[^A-Za-z0-9_])(Any)?(Timers|Outbox|Subs)([^A-Za-z0-9_]|$)'
TASKS_FLOOR_firmware_timer=1
tasks_names=$(count_re names "$TASKS_RE")
tasks=$(( tasks_names + $(count_re gated "$TASKS_RE") ))
floor_var="TASKS_FLOOR_$name"; tasks_floor=${!floor_var:-0}
if [ "$tasks_floor" -gt 0 ]; then
  tasks_bound="names build $tasks_names, floor $tasks_floor"
  if [ "$tasks_names" -lt "$tasks_floor" ]; then
    fail "$name: $tasks_names deferred-work symbols in the $FIRMWARE_NAMES_PROFILE build, expected at least $tasks_floor -- this binary exists to price a timer and its delivery, so its .text measures nothing without them"
    continue
  fi
else
  tasks_bound="bound 0"
  if [ "${tasks:-0}" -ne 0 ]; then
    fail "$name: $tasks deferred-work symbols linked into $BIN and $NAMES_BIN together, expected 0"
    echo "" >&2
    printf '%s\n%s\n' "$NM" "$NM_GATED" | grep -E "$TASKS_RE" | head -5 >&2
    echo "" >&2
    echo "This firmware's application declares no timer and no outbox, so it" >&2
    echo "must link none of the tables, and the inbox and the spawner are" >&2
    echo "behind \`std\` (docs/plan-tasks.md T28.7; M92/T92.31)." >&2
    continue
  fi
fi

# **Two forbidden symbol classes, counted -- M52/T52.2 (R11-F1, R11-F2).**
# Properties, gated by the quantity they name, not by the ceiling
# (docs/plan-embedded-footprint.md §0 rule 2), which absorbed both
# regressions with room to spare:
#   float formatting -- one `f32::clamp` once linked 26.5 KB of
#     `core::num::flt2dec` through its panic message, in a GUI that
#     formats no floats (docs/results-embedded.md);
#   soft `f64` -- the FPU is single-precision, so any `f64` becomes
#     `compiler_builtins` calls: the `__aeabi_d*` ABI names, the
#     `__*df*` family (`__adddf3`, `__floatsidf`, `__truncdfsf2`,
#     `__extendsfdf2`, ...) and the `__aeabi_*2d` conversions.
# Kept separate so a failure says which property broke; both bound 0 in
# every binary. Matched on the demangled name anywhere, so the
# `compiler_builtins::float::add::__adddf3` form counts as well as the
# bare ABI alias.
FLOAT_FMT_RE='core::num::flt2dec|core::fmt::float'
SOFT_F64_RE='(^|[^A-Za-z0-9_])__(aeabi_d[a-z0-9]+|aeabi_[a-z0-9]*2d|[a-z]*df[a-z0-9]*)([^A-Za-z0-9_]|$)'
#
# Each is counted in both builds (D15), and the line says which. Float
# formatting can only show on the names build: it is reached through a
# panic message, and under `size` (LTO, `panic = "abort"`, a handler that
# ignores its argument) the linker drops every panic message, so the
# `f32::clamp` that costs 22.8 KB on `release` costs the gated binary
# nothing. A device whose handler prints pays it, which is why the class
# stays forbidden. Soft `f64` is arithmetic and shows in both.
float_fmt_n=$(count_re names "$FLOAT_FMT_RE"); float_fmt_g=$(count_re gated "$FLOAT_FMT_RE")
soft_f64_n=$(count_re names "$SOFT_F64_RE"); soft_f64_g=$(count_re gated "$SOFT_F64_RE")
float_fmt=$((float_fmt_n + float_fmt_g)); soft_f64=$((soft_f64_n + soft_f64_g))
if [ "$float_fmt" -ne 0 ]; then
    fail "$name: float-fmt symbols $float_fmt (bound 0) -- float formatting is linked ($float_fmt_n in the $FIRMWARE_NAMES_PROFILE build, $float_fmt_g in the $FIRMWARE_PROFILE build):"
    printf '%s\n%s\n' "$NM" "$NM_GATED" | grep -E -- "$FLOAT_FMT_RE" | head -5 | sed 's/^/    /' >&2
fi
if [ "$soft_f64" -ne 0 ]; then
    fail "$name: soft-f64 symbols $soft_f64 (bound 0) -- double-precision arithmetic is linked ($soft_f64_n in the $FIRMWARE_NAMES_PROFILE build, $soft_f64_g in the $FIRMWARE_PROFILE build):"
    printf '%s\n%s\n' "$NM" "$NM_GATED" | grep -E -- "$SOFT_F64_RE" | head -5 | sed 's/^/    /' >&2
fi
# **A third class: the message for a `str` slice's boundary panic --
# M92/T92.40 (R-g-emb-3).** `&s[a..b]` on a `str` can panic, and its
# message quotes the string with `{:?}`, which links
# `core::str::slice_error_fail`, `char::escape_debug_ext` and
# `core::unicode::printable::is_printable` with its tables: 2,324 B of
# `.text` on `release` for a message the fixture's handler never shows
# (docs/results-embedded.md, "What T92.40's symbols are worth under LTO").
# Exactly those three, bound 0, in both builds. Like float formatting it
# is a names-build class in practice: on `size` the linker drops the
# formatting and leaves two stubs of 52 B, so the gated bytes barely
# move, and a device whose handler prints pays the whole of it.
# `Formatter::pad` is printed and not judged: `Display` for a `&str`
# reaches it from other paths.
STR_PANIC_RE='core::str::slice_error_fail|core::unicode::printable::is_printable|escape_debug_ext'
str_panic_n=$(count_re names "$STR_PANIC_RE"); str_panic_g=$(count_re gated "$STR_PANIC_RE")
str_panic=$((str_panic_n + str_panic_g))
fmt_pad=$(( $(count 'core::fmt::Formatter::pad') + $(count_gated 'core::fmt::Formatter::pad') ))
if [ "$str_panic" -ne 0 ]; then
    fail "$name: str-panic symbols $str_panic (bound 0) -- a str slice's panic message is linked ($str_panic_n in the $FIRMWARE_NAMES_PROFILE build, $str_panic_g in the $FIRMWARE_PROFILE build); slice with \`str::get\`:"
    printf '%s\n%s\n' "$NM" "$NM_GATED" | grep -E -- "$STR_PANIC_RE" | head -5 | sed 's/^/    /' >&2
fi
# No `continue` here: the ceiling line below still prints, so a red
# count beside a green `.text` shows the count is not riding on it.

forbid_var="FORBID_$name"; xfail_var="XFAIL_$name"; forbid_line=""
for pat in ${!forbid_var:-}; do
    # Both builds: a function a vtable holds keeps its symbol under LTO
    # too (the alloc-tier record below shows 4 on `size`, 10 on `release`).
    n=$(( $(count "$pat") + $(count_gated "$pat") ))
    forbid_line="$forbid_line, $n $pat (bound 0)"
    xf=${!xfail_var:-}
    if [ "$n" -ne 0 ] && [ -n "$xf" ]; then
        echo "text: $name: expected red -- $n $pat symbols linked, bound 0 ($xf)"
    elif [ "$n" -ne 0 ]; then
        fail "$name: $n $pat symbols linked, bound 0:"
        printf '%s\n%s\n' "$NM" "$NM_GATED" | grep -F -- "$pat" | head -5 | sed 's/^/    /' >&2
    elif [ -n "$xf" ]; then
        fail "$name: expected red ($xf), but 0 $pat symbols are linked -- remove the XFAIL"
    fi
done

text=$(size -A "$BIN" | awk '$1 == ".text" {print $2}')
[ -n "$text" ] || { fail "$name: could not read .text from $BIN"; continue; }
names_text=$(size -A "$NAMES_BIN" | awk '$1 == ".text" {print $2}')
[ -n "$names_text" ] || { fail "$name: could not read .text from $NAMES_BIN"; continue; }

pct=$(awk -v t="$text" -v c="$CEILING" 'BEGIN { printf "%.1f", 100 * t / c }')

# The ceiling is the gated profile's. A run that names another profile and
# no ceiling of its own (FULGURITE_TEXT_CEILING) is a record: its bytes are
# printed against the ceiling and not judged by it, and the line says so.
judged=""
if [ "$FIRMWARE_PROFILE" != "$FIRMWARE_GATED_PROFILE" ] && [ -z "${FULGURITE_TEXT_CEILING:-}" ]; then
    judged=" -- NOT JUDGED: the ceiling is the '$FIRMWARE_GATED_PROFILE' profile's"
fi
if [ -z "$judged" ] && [ "$text" -gt "$CEILING" ]; then
  fail "$name: .text is $text B, over the $CEILING B ceiling by $((text - CEILING)) B"
  echo "" >&2
  echo "$((CEILING_DEFAULT / 1024)) KB on the '$FIRMWARE_GATED_PROFILE' profile (D15) is the budget" >&2
  echo "docs/results-embedded.md sets. Shrink it, or re-budget there with the argument." >&2
  continue
fi

[ "$name" = firmware ] && { paint_text=$text; paint_names_text=$names_text; }
if [ "$name" = firmware_bind ]; then
    own=$(nm -C -S --radix=d "$NAMES_BIN" | awk '$3 ~ /^[TtWw]$/ && /fulgurite::bind::|update_marked|TextTarget/ {s += $2} END {print s + 0}')
    echo "text: bind firmware: binding's own symbols $own B in the $FIRMWARE_NAMES_PROFILE build (bound $BIND_OWN); .text $text (paint-only ${paint_text:-?}, delta $((text - ${paint_text:-0})), a different tree and two frames -- record)"
    [ "$own" -gt 0 ] || fail "bind firmware: no binding symbol found in $NAMES_BIN -- the pattern or the binary is wrong, so the bound proves nothing"
    [ "$own" -le "$BIND_OWN" ] || fail "bind firmware: the binding's own symbols are $own B in the $FIRMWARE_NAMES_PROFILE build, over $BIND_OWN"
fi
if [ "$name" = firmware_cascade ]; then
    d=$((text - ${paint_text:-0}))
    echo "text: cascade firmware: .text $text (paint-only ${paint_text:-?}, delta $d; bound $CASCADE_DELTA); $FIRMWARE_NAMES_PROFILE delta $((names_text - ${paint_names_text:-0})) (record)"
    [ -n "${paint_text:-}" ] && [ "$d" -le "$CASCADE_DELTA" ] || fail "cascade firmware: .text $text is $d B over the paint-only ${paint_text:-?}, bound $CASCADE_DELTA -- a stylesheet costs more than the cascade (R12-F4)"
fi
if [ "$name" = firmware_partial ]; then
    # **The rasteriser's share, by crate** (M92/T92.43): the device
    # canvas and the core's kernels it shares with the desktop, and
    # beside them retention and the scale wrapper, which a partial update
    # adds. A record. Read from both builds and labelled: under `size`
    # LTO inlines into callers, so its sums are a floor; the names build
    # keeps each function, without LTO.
    share() {  # share BIN -> "device raster retain scaled" in bytes
        nm -C -S --radix=d "$1" | awk '$3 ~ /^[TtWw]$/ {
            if ($0 ~ /fulgurite_device::/) d += $2
            else if ($0 ~ /fulgurite::raster::/) r += $2
            else if ($0 ~ /fulgurite::retain::/) k += $2
            else if ($0 ~ /fulgurite::display::Scaled/) s += $2
        } END {print d + 0, r + 0, k + 0, s + 0}'
    }
    read -r gd gr gk gs <<<"$(share "$BIN")"
    read -r nd nr nk ns <<<"$(share "$NAMES_BIN")"
    echo "text: partial firmware: the rasteriser's share on '$FIRMWARE_PROFILE' (a floor): fulgurite_device $gd B + fulgurite::raster $gr B = $((gd + gr)) B of $text; retention $gk B, Scaled $gs B (record)"
    echo "text: partial firmware: the same on '$FIRMWARE_NAMES_PROFILE': fulgurite_device $nd B + fulgurite::raster $nr B = $((nd + nr)) B of $names_text; retention $nk B, Scaled $ns B (record)"
fi
echo "text: $name: .text $text B of $CEILING ($pct% of budget) on '$FIRMWARE_PROFILE'$judged; names ($FIRMWARE_NAMES_PROFILE): $toggles Toggle symbols$pre_line; both builds: $tasks task symbols ($tasks_bound), float-fmt symbols $float_fmt (bound 0), soft-f64 symbols $soft_f64 (bound 0), str-panic symbols $str_panic (bound 0; Formatter::pad $fmt_pad, record)$forbid_line"
# The opt-level 3 row (D15): what every record before 2026-11-18 was
# measured on. Printed so docs/results-embedded.md's `release` column can
# be re-read; no bound reads it.
echo "text: record ($FIRMWARE_NAMES_PROFILE, not gated): $name .text $names_text B"
MEASURED="$MEASURED $name=$text:$names_text"
if [ "$name" = firmware ]; then
    read -r RODATA FLASH <<<"$(size -A "$BIN" | awk '$1 == ".rodata" {r = $2} $1 == ".text" || $1 == ".rodata" || $1 == ".ARM.exidx" {f += $2} END {print r + 0, f + 0}')"
fi

# The headline: the first `| `.text` | ... | **N B** |` row of the doc,
# which is the headline table by construction (it precedes the history).
# It states the paint-only firmware ON THE GATED PROFILE; the others'
# rows, in the binaries table, are held after the loop (M96/T96.18). With FULGURITE_FIRMWARE_PROFILE naming another profile the
# comparison would be of two different quantities, so it is skipped and
# says so -- that run is a record, not the gate.
[ "$name" = firmware ] || continue
if [ "$FIRMWARE_PROFILE" != "$FIRMWARE_GATED_PROFILE" ]; then
    echo "text: headline NOT COMPARED: this run built '$FIRMWARE_PROFILE', and the headline is the '$FIRMWARE_GATED_PROFILE' figure"
    continue
fi
head=$(python3 - "$DOC" <<'PY'
import re, sys
m = re.search(r"^\| `\.text` \| [^|]*\| \*\*([0-9,]+) B\*\*", open(sys.argv[1]).read(), re.M)
print(m.group(1).replace(",", "") if m else "")
PY
)
[ -n "$head" ] || { fail "no headline .text row in $DOC"; continue; }
delta=$(awk -v t="$text" -v h="$head" 'BEGIN { printf "%.2f", 100 * (t - h) / h }')
over=$(awk -v d="$delta" -v tol="$TOLERANCE_PCT" 'BEGIN { d = d < 0 ? -d : d; print (d > tol) ? 1 : 0 }')

echo "text: $text B measured, $head B in the results doc's headline (delta $delta%, tolerance $TOLERANCE_PCT%)"
if [ "$over" -eq 1 ]; then
  fail "the headline in $DOC is $delta% off the linked firmware -- re-measure"
  echo "and rewrite the headline (keeping the history below it, dated)." >&2
fi
done

# **Every row of the binaries table, and the flash and `.rodata` rows of
# the headline** -- M96/T96.18 (R-j-embedded-3). Until then only the
# paint-only `.text` above was held to the doc, and the table under the
# headline, which says it is "the current measurement", sat M92 group 8's
# figures for two milestones (firmware_interactive 35,208 B against a
# linked 36,126, +2.6%; the flash row 29,222 B against its own sections'
# 28,730). The family is every binary this script builds: each must have
# a row, its `size` figure within the tolerance, its "of 46 KB" and "left
# under" columns the arithmetic of that figure (so they cannot go stale
# beside it), and its `release` column within the tolerance of the names
# build, which is Cargo's release. Skipped, and saying so, on a run that
# built another profile.
if [ "$FIRMWARE_PROFILE" != "$FIRMWARE_GATED_PROFILE" ]; then
    echo "text: binaries table NOT COMPARED: this run built '$FIRMWARE_PROFILE'"
else
    python3 - "$DOC" "$TOLERANCE_PCT" "$CEILING_DEFAULT" "$FIRMWARE_BINS" "$MEASURED" "$RODATA" "$FLASH" "$FIRMWARE_NAMES_PROFILE" <<'PY' || rc=1
import re, sys
doc, tol, ceiling, bins, measured, rodata, flash, names = sys.argv[1:9]
tol, ceiling = float(tol), int(ceiling)
text = open(doc, encoding="utf-8").read()
num = lambda s: int(s.replace(",", ""))
got = {}
for item in measured.split():
    name, v = item.split("=")
    g, n = v.split(":")
    got[name] = (int(g), int(n))
bad = 0
def judge(what, doc_v, meas):
    global bad
    d = 100.0 * (meas - doc_v) / doc_v
    ok = abs(d) <= tol
    print(f"text: table: {what}: doc {doc_v:,} B, measured {meas:,} B (delta {d:+.2f}%, tolerance {tol:g}%)"
          + ("" if ok else " -- STALE"))
    if not ok:
        bad += 1
# The table under the headline: the first one with this header, to its
# first blank line (the history below has tables of the same shape).
head = "| binary | `size` (gated) | of 46 KB |"
at = text.find(head)
table = text[at:text.find("\n\n", at)] if at >= 0 else ""
rows = {m[0]: m[1:] for m in re.findall(r"^\| `(firmware\w*)` \| \*\*([0-9,]+)\*\* \| ([^|]*) \| ([^|]*) \| ([^|]*) \|$", table, re.M)}
names_list = bins.split()
print(f"text: table: {len(rows)} binaries-table rows read for {len(names_list)} binaries built")
for name in names_list:
    if name not in rows:
        print(f"text: table: `{name}` has no row in {doc}'s binaries table -- STALE"); bad += 1; continue
    if name not in got:
        print(f"text: table: `{name}` was not measured this run, so its row is not checked"); bad += 1; continue
    gated, pct, left, rel = rows[name]
    g, n = got[name]
    judge(f"{name} size", num(gated), g)
    want_pct = f"{100.0 * num(gated) / ceiling:.1f}%"
    want_left = f"{ceiling - num(gated):,}"
    if pct.strip() != want_pct or left.strip() != want_left:
        print(f"text: table: {name}: \"of 46 KB\" {pct.strip()} and \"left under\" {left.strip()} are not the "
              f"arithmetic of its {gated} B ({want_pct}, {want_left}) -- STALE"); bad += 1
    judge(f"{name} {names} (the names build)", num(rel.strip()), n)
for label, pat, meas in (("headline .rodata", r"^\| `\.rodata` \| [^|]*\| ([0-9,]+) B \|", rodata),
                         ("headline flash image", r"^\| Flash image [^|]*\| [^|]*\| \*\*([0-9,]+) B\*\*", flash)):
    m = re.search(pat, text, re.M)
    if not m:
        print(f"text: table: no {label} row in {doc} -- the parse is blind"); bad += 1; continue
    if not meas:
        print(f"text: table: {label}: the paint-only firmware was not measured"); bad += 1; continue
    judge(label, num(m.group(1)), int(meas))
if bad:
    print(f"text: table: {bad} row(s) of {doc} off the linked firmwares -- re-measure and rewrite them "
          "(keeping the history, dated)", file=sys.stderr)
sys.exit(1 if bad else 0)
PY
fi

# **A record, not a gate** (M52/T52.4, docs/plan-embedded-footprint.md §2.4):
# the cascade-only firmware at the M13 device's `alloc` tier, where arenas
# exist and the arena loop still asks every node through the vtable. Its
# own target directory, so the leaf builds above are not relinked.
# On the gated profile since D15 (it was hard-coded `--release`).
# shellcheck disable=SC2046
if json=$(CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target}/firmware-alloc" cargo build $(firmware_profile_args) -q -p embedded \
        --bin firmware --bin firmware_cascade --features firmware,alloc-tier \
        --target "$FIRMWARE_TARGET" --message-format=json); then
    at=$(printf '%s\n' "$json" | python3 -c '
import json, sys
exe = {}
for line in sys.stdin:
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if m.get("reason") == "compiler-artifact" and m.get("executable"):
        exe[m["target"]["name"]] = m["executable"]
print(exe.get("firmware", ""), exe.get("firmware_cascade", ""))
')
    read -r ap ac <<<"$at"
    tp=$(size -A "$ap" | awk '$1 == ".text" {print $2}')
    tc=$(size -A "$ac" | awk '$1 == ".text" {print $2}')
    ev=$(nm -C "$ac" | grep -cF on_event || true)
    echo "text: record (alloc tier, '$FIRMWARE_PROFILE', not gated): cascade firmware .text $tc (paint-only $tp, delta $((tc - tp))), on_event symbols $ev -- the arena loop's vtable, until a has-arenas constant (M26 finding 9)"
else
    fail "the alloc-tier record build failed"
fi
exit "$rc"
