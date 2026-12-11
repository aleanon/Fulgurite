#!/usr/bin/env bash
# `just stack`: the embedded stack, MEASURED -- M52/T52.6
# (docs/plan-embedded-footprint.md §2.6, R11-F3).
#
# docs/results-embedded.md reported a stack model as "Measured", and the
# fixture asserts that model at compile time. A 4 KB local in a widget's
# `layout` leaves the assert green, because the tree's consts did not
# change. This runs fixtures/embedded/src/bin/fwq.rs under qemu
# (mps2-an386, a Cortex-M4F): it paints the stack, runs a cold and a warm
# frame, a typed character and a bound update, scans what each used, and
# prints one line per call over semihosting. Since M92/T92.31 it also runs
# a timer session, whose stack is one more line and whose count is held
# to 25 below. Here:
#
#   1. the CALIBRATION first: a known 2,000 B local must measure
#      2,000-2,100 B, so a broken painting method fails loudly instead of
#      reading 0 (or the whole region);
#   2. `landed:` -- qemu exits 1 unless the typed character reached the
#      field and the binding reported where it wrote, so the figures are
#      not the price of no-ops;
#   3. every `stack:` line <= 4,096 B (a line that names no model says
#      `(budget only)`, and one printed with a model must be one judged
#      against it, M95/T95.19, R-i-close-8), on the GATED profile -- `size`
#      since D15 of docs/plan-goal-fixes-d06e7bec.md (it was `release`);
#      the dev profile's figures are printed as a record;
#   4. the model `tree_stack_bytes` bounds every gated FRAME it is
#      printed beside (the shape sweep, 3 to 16, and the device's frames; at
#      least four lines of each, or the parse read nothing), so
#      the constant cannot drift into a claim again without this saying so;
#   4b. the partial path's model, `partial_tree_stack_bytes`, bounds
#      both "partial update" lines it is printed beside (M95/T95.16,
#      R-i-embedded-2; the owner's Q2): a partial update -- `Recording`
#      over `Streaming` into a band, what a panel without a framebuffer
#      runs -- used about 1.8x the cold frame's model, and only the
#      budget judged it. Each line must name a `partial model`, and both
#      must be read; and since M95/T95.19 (the owner's Q10) the same path
#      at depths 3-6 (`fwq_deep`'s "partial sweep" lines, all eight read,
#      none 0 B), so the model's slope is judged, not assumed; since
#      M97/T97.16 depths 3-16 with the first frame measured too (42
#      lines), and a line whose model is over the budget is held to the
#      model and recorded, not to the budget; since M98/T98.24 on four
#      shapes (168 lines);
#   4c. (M97/T97.16, R-k-embedded-docs-goals-1..3) the cold sweep covers
#      depths 3-16, and each series' least-squares slope must not exceed
#      the model's slope; since M98/T98.24 (R-m-embedded-docs-goals-1, -2)
#      twelve series, one per shape and child count, each judged against
#      its own trees' model and printed by name; since M100/T100.18
#      (R-o-embedded-docs-goals-1) twenty-one, `Option`, `Either` and every
#      hand-written container the leaf tier can build among them, and
#      `tools/source-index/tests/stack_series.rs` holds the list to the
#      source's containers;
#   5. the cold frame and its model are the figures
#      docs/results-embedded.md's headline Stack row states (M95/T95.16,
#      R-i-embedded-1): the frame within TOLERANCE_PCT, as check_text.sh
#      holds `.text`, and the model exactly. The headline read 1,288 B
#      while the frame measured 1,328 B, at the model, so the doc showed
#      40 B of room the gate did not have. Skipped, and said, on a
#      profile other than the gated one, as check_text.sh does.
#
# Needs qemu-system-arm: without it this exits 77 (scripts/probe.sh), which
# M43's skip policy counts as not run, never as a pass.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

BUDGET=4096
CAL_LO=2000
CAL_HI=2100
DOC=docs/results-embedded.md
TOLERANCE_PCT=1

./scripts/probe.sh thumb qemu || exit $?
# shellcheck source=lib/firmware.sh
source scripts/lib/firmware.sh

run() {  # run BIN -> qemu's output; exit status is qemu's
    timeout 60 qemu-system-arm -M mps2-an386 -nographic -monitor none \
        -semihosting-config enable=on,target=native -kernel "$1" </dev/null 2>&1
}

# The gated leg honours FULGURITE_FIRMWARE_PROFILE (M92/T92.2,
# scripts/lib/firmware.sh): unset is the gated profile, `size` (D15). The
# budget and the model were set on `release`, and were kept as they stood
# because every `size` figure is under the `release` one
# (docs/results-embedded.md, "The stack, under each"). Since M96/T96.18
# (R-j-embedded-1, the owner's Q1) the model is claimed for `size` alone:
# `release` frames run over it, and are recorded, not gated.
#
# `size` sets `panic = "abort"`, which changes nothing this reads: a
# `no_std` binary still calls its `#[panic_handler]`, and fwq's exits
# qemu with status 1 through semihosting, so a panic is still the
# "fwq exited" failure below (shown at D15 with a planted `panic!`).
PROFILE=${FULGURITE_FIRMWARE_PROFILE:-$FIRMWARE_GATED_PROFILE}
prof=$(firmware_profile_args) || exit 1
# shellcheck disable=SC2086
rel=$(firmware_build_one fwq $prof) || exit 1
echo "stack: profile $PROFILE"
out=$(run "$rel"); qrc=$?
printf '%s\n' "$out" | sed "s/^/  $PROFILE| /"
# The partial path at depths 3-6 (M95/T95.19, the owner's Q10): a binary
# of its own, so its code does not move fwq's figures (fwq_deep.rs).
# shellcheck disable=SC2086
deep=$(firmware_build_one fwq_deep $prof) || exit 1
dout=$(run "$deep"); drc=$?
printf '%s\n' "$dout" | sed "s/^/  $PROFILE deep| /"

rc=0
fail() { echo "stack: $*" >&2; rc=1; }

cal=$(printf '%s\n' "$out" | sed -nE 's/^calibrate: ([0-9]+) B.*/\1/p')
if [ -z "$cal" ]; then
    fail "no calibration line from $rel (qemu exit $qrc)"
    exit 1
fi
if [ "$cal" -lt "$CAL_LO" ] || [ "$cal" -gt "$CAL_HI" ]; then
    fail "calibration measured $cal B for a known 2000 B local, outside $CAL_LO-$CAL_HI -- the painting method is broken, so no figure below means anything"
    exit 1
fi
echo "stack: calibration $cal B for a 2000 B local (bound $CAL_LO-$CAL_HI)"

if [ "$qrc" -ne 0 ]; then
    fail "fwq exited $qrc: the calls did not land (see 'landed:'), or it faulted or panicked"
fi
if [ "$drc" -ne 0 ]; then
    fail "fwq_deep exited $drc: a partial sweep's update sent nothing, or it faulted or panicked"
fi
dcal=$(printf '%s\n' "$dout" | sed -nE 's/^calibrate: ([0-9]+) B.*/\1/p')
if [ -z "$dcal" ] || [ "$dcal" -lt "$CAL_LO" ] || [ "$dcal" -gt "$CAL_HI" ]; then
    fail "fwq_deep's calibration read '${dcal:-nothing}' for a known 2000 B local, outside $CAL_LO-$CAL_HI"
fi

n=0; np=0; ns=0
while IFS='|' read -r call used which model; do
    n=$((n + 1))
    if [ "$which" = "budget " ]; then
        echo "stack: $call $used B / $BUDGET (budget only)"
    else
        echo "stack: $call $used B / $BUDGET (${which}model $model)"
    fi
    # A partial sweep line deeper than the 4 KB budget admits BY THE MODEL
    # (M97/T97.16) is a tree `assert_stack_budget!`-style asks refuse at
    # 4 KB: recorded and judged against the model, not the budget. Every
    # other line, and every sweep line the model admits, fits the budget.
    case $call in
        "partial sweep "*) if [ "$which" = "partial " ] && [ "$model" -gt "$BUDGET" ]; then
            echo "stack: $call: the model ($model B) is over the $BUDGET B budget at this depth, so the budget does not claim it (recorded)"
        else [ "$used" -le "$BUDGET" ] || fail "$call used $used B, over the $BUDGET B budget by $((used - BUDGET)) B"; fi ;;
        *) [ "$used" -le "$BUDGET" ] || fail "$call used $used B, over the $BUDGET B budget by $((used - BUDGET)) B" ;;
    esac
    # A line has a model exactly when this judges it against one
    # (M95/T95.19, R-i-close-8): fwq printed the device's cold-frame
    # model beside a timer session of another tree, which read above it.
    if [ "$which" = "budget " ]; then
        case $call in
            *frame|"partial update, "*|"partial sweep "*) fail "$call is printed '(budget only)', but a frame or a partial update is judged against its model" ;;
        esac
        continue
    fi
    case $call in
        *frame|"partial update, "*|"partial sweep "*) ;;
        *) fail "$call is printed beside a model ($model B) that is not judged against it -- only a frame of the tree (tree_stack_bytes) and a partial update (partial_tree_stack_bytes) have one; print it '(budget only)' (M95/T95.19, R-i-close-8)" ;;
    esac
    case $call in
        "partial update, "*|"partial sweep "*)
            case $call in "partial update, "*) np=$((np + 1)) ;; *) ns=$((ns + 1)); [ "$used" -gt 0 ] || fail "$call read 0 B: fwq's partial sweep did not land (its update sent nothing, or the tree lacks the device's readout and field)" ;; esac
            if [ "$which" != "partial " ]; then
                fail "$call is printed beside the cold frame's model ($model B), not the partial path's -- fwq must name 'partial model'"
            elif [ "$used" -gt "$model" ]; then
                fail "$call used $used B, above the partial-path model partial_tree_stack_bytes = $model B -- a partial update outgrew its model; find what grew before refitting desc::PARTIAL_STACK_BASE_BYTES or a level's terms (docs/results-embedded.md)"
            fi ;;
        # After the partial arm: "partial update, first frame" ends in
        # "frame" too, and is the partial path's (M95/T95.19).
        *frame) [ "$used" -le "$model" ] || fail "$call used $used B, above the model tree_stack_bytes = $model B -- a frame outgrew the model; find what grew before refitting desc::STACK_BASE_BYTES (docs/results-embedded.md)" ;;
    esac
done < <(printf '%s\n%s\n' "$out" "$dout" | sed -nE \
    -e 's/^stack: (.+) ([0-9]+) B \/ [0-9]+ \((partial )?model ([0-9]+)\)$/\1|\2|\3|\4/p' \
    -e 's/^stack: (.+) ([0-9]+) B \/ [0-9]+ \(budget only\)$/\1|\2|budget |0/p')
[ "$np" -eq 3 ] || fail "read $np 'stack: partial update' lines from fwq, expected 3 (first frame, label change, caret toggle) -- the partial path's model judged nothing"
[ "$ns" -eq 168 ] || fail "read $ns 'stack: partial sweep' lines from fwq_deep, expected 168 (four shapes at depths 3-16: first frame, label change and caret toggle) -- the partial model was judged at no depth but the device's"
[ "$n" -ge 4 ] || fail "read $n stack lines from fwq, expected 4 (cold, warm, typed, bound)"

# The headline (5. above): the doc's `| Stack | ... | **N B** a cold frame
# (model M) ...` row, which precedes the history by construction.
read -r cold cmodel <<<"$(printf '%s\n' "$out" | sed -nE 's/^stack: cold frame ([0-9]+) B \/ [0-9]+ \(model ([0-9]+)\)$/\1 \2/p')"
if [ "$PROFILE" != "$FIRMWARE_GATED_PROFILE" ]; then
    echo "stack: headline NOT COMPARED: this run built '$PROFILE', and the headline is the '$FIRMWARE_GATED_PROFILE' figure"
elif [ -z "${cold:-}" ]; then
    fail "no 'stack: cold frame' line to compare with the headline"
else
    read -r hcold hmodel <<<"$(python3 -c '
import re, sys
m = re.search(r"^\| Stack \| [^|]*\| \*\*([0-9,]+) B\*\* a cold frame \(model ([0-9,]+)\)", open(sys.argv[1]).read(), re.M)
print(m.group(1).replace(",", ""), m.group(2).replace(",", "")) if m else print("")
' "$DOC")"
    if [ -z "${hcold:-}" ] || [ -z "${hmodel:-}" ]; then
        fail "no headline Stack row ('**N B** a cold frame (model M)') in $DOC"
    else
        delta=$(awk -v t="$cold" -v h="$hcold" 'BEGIN { printf "%.2f", 100 * (t - h) / h }')
        over=$(awk -v d="$delta" -v tol="$TOLERANCE_PCT" 'BEGIN { d = d < 0 ? -d : d; print (d > tol) ? 1 : 0 }')
        echo "stack: cold frame $cold B measured (model $cmodel), $hcold B (model $hmodel) in the results doc's headline (delta $delta%, tolerance $TOLERANCE_PCT%; the model exactly)"
        [ "$over" -eq 0 ] || fail "the headline in $DOC states a $hcold B cold frame, $delta% off the $cold B measured -- re-measure and rewrite the headline (keeping the history below it, dated)"
        [ "$hmodel" -eq "$cmodel" ] || fail "the headline in $DOC states the model as $hmodel B; tree_stack_bytes is $cmodel B"
    fi
fi
printf '%s\n' "$out" | grep -qE '^stack: partial update, label change [0-9]+ B' || fail "no 'stack: partial update' line from fwq -- a partial update's stack is in no gate"

# The sweep reads its lines the same way, so it has the same floor
# (M91/T91.53, R-scripts-gates-6): a reworded line in fwq.rs read 0
# sweep lines, judged nothing, and passed.
#
# The slope (M97/T97.16, R-k-embedded-docs-goals-1, -2, -3): every line
# under its model is not enough, because a slope the model understates is
# covered by the intercept at shallow depths and found only deeper (M52's
# sweep stopped at 6, where 272 B a level still passed against a measured
# 304). So each series is fitted by least squares over its depths, and the
# fit must not exceed the model's own slope, read from the same lines'
# models.
#
# By shape (M98/T98.24, R-m-embedded-docs-goals-1, -2): M97 fitted one
# series, a single-child column, which costs exactly the slope it was
# fitted to, so a level that costs more -- a column holding its child
# between two labels grew 360 B a level -- could not turn the fit red.
# Each series now names its shape and child count, each is judged against
# `tree_stack_bytes` (or `partial_tree_stack_bytes`) of its own trees, and
# the shapes swept are printed with how many depths each read.
judge_sweeps() {  # kind ("cold frame" or "partial <what>"), then "shape children depth used model" lines
    python3 -c '
import sys
kind = sys.argv[1]
want_series = int(sys.argv[2])
series = {}
for l in sys.stdin:
    if not l.strip():
        continue
    shape, children, depth, used, model = l.split()
    series.setdefault((shape, int(children)), []).append((int(depth), int(used), int(model)))
if len(series) != want_series:
    print(f"FAIL {kind}: read {len(series)} series, expected {want_series} -- the sweep read too little"); sys.exit()
swept = ", ".join(f"{s} x{c} ({len(r)})" for (s, c), r in series.items())
print(f"ok {kind}: swept {swept}")
for (shape, children), rows in series.items():
    name = f"{kind}, {shape} with {children} children"
    if len(rows) < 14:
        print(f"FAIL {name}: {len(rows)} depths, expected 14 (3 to 16) -- the fit read nothing"); continue
    rows.sort()
    for d, u, m in rows:
        if u > m:
            print(f"FAIL {name}: depth {d} used {u} B, above the model {m} B -- a level outgrew its shape'"'"'s terms")
    xs = [r[0] for r in rows]; ys = [r[1] for r in rows]; ms = [r[2] for r in rows]
    n = len(rows); mx = sum(xs) / n; my = sum(ys) / n
    fit = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sum((x - mx) ** 2 for x in xs)
    model = (ms[-1] - ms[0]) / (xs[-1] - xs[0])
    step = max(b - a for a, b in zip(ys, ys[1:]))
    room = min(m - u for _, u, m in rows)
    verdict = "FAIL" if fit > model else "ok"
    print(f"{verdict} {name}: fitted {fit:.1f} B a level over depths {xs[0]}-{xs[-1]}, largest step {step} B, model slope {model:.0f} B, least room {room} B")
' "$1" "$2"
}
sweeps=$(printf '%s\n' "$out" | sed -nE 's/^sweep: ([A-Za-z]+) children ([0-9]+) depth ([0-9]+) cold frame ([0-9]+) B \(model ([0-9]+)\)$/\1 \2 \3 \4 \5/p' | judge_sweeps "cold frame" 21)
for what in "first frame" "label change" "caret toggle"; do
    sweeps+=$'\n'$(printf '%s\n' "$dout" | sed -nE "s/^stack: partial sweep ([A-Za-z]+) children ([0-9]+) depth ([0-9]+) $what ([0-9]+) B \/ [0-9]+ \(partial model ([0-9]+)\)\$/\1 \2 \3 \4 \5/p" | judge_sweeps "partial $what" 4)
done
while read -r verdict rest; do
    [ -n "$verdict" ] || continue
    echo "stack: sweep: $rest"
    [ "$verdict" = ok ] || fail "sweep: $rest -- raise the term of that shape in fulgurite::desc (LEVEL_STACK_BYTES, LINE_CHILD_STACK_BYTES, CHILD_STACK_BYTES, WRAPPER_STACK_BYTES or LEAF_STACK_BYTES) to at least what was measured, never the intercept alone"
done <<<"$sweeps"

# A timer below std (M92/T92.31): fwq runs the fixture's clock session,
# one 120 ms timer over 3,000 simulated ms, and says how many times the
# application's handler ran. 25 is the count fixtures/embedded/tests/timer.rs
# asserts on the host; here it is the device's arithmetic (a 64-bit
# division, on thumb a library call) that produced it. A missing line is a
# failure, not a pass: the parse read nothing.
ticks=$(printf '%s\n' "$out" | sed -nE 's/^timer: handler ran ([0-9]+) times over 3000 ms \(bound 25\)$/\1/p')
if [ -z "$ticks" ]; then
    fail "no 'timer:' line from fwq -- the clock session did not run or its line was reworded"
else
    echo "stack: timer: handler ran $ticks times over 3000 ms under qemu (bound 25)"
    [ "$ticks" -eq 25 ] || fail "the 120 ms timer ran its handler $ticks times over 3000 ms under qemu, expected 25"
fi

# What a capacity costs (M92/T92.36). fwq runs the clock session on two
# applications that differ only in their timer table -- one slot, and
# eight -- with each application and its arrays whole on the measured
# stack. The tables were 8 timers and 32 requests for every application
# until T92.36, so the eight-slot line is what a one-timer firmware's
# table used to be. Three things are held, each printed:
#   * both sessions ran (25 firings each), or the peaks price nothing;
#   * the two applications differ by exactly seven slots of 40 B: the
#     table's size is the deterministic half of the claim, and a `size_of`
#     that did not move means the capacity is not the application's;
#   * the one-slot peak is LOWER. By how much is printed and not bounded:
#     the two sessions are two monomorphisations, and the optimiser lays
#     their frames out separately (200 B of the 280 B at T92.36; and with
#     the applications built by a by-value constructor, a temporary copy
#     of each made the one-slot peak 1,388 B HIGHER, which is why fwq
#     builds them with `Default`).
SLOT=40
cap=$(printf '%s\n' "$out" | sed -nE 's/^capacity: Timers<([0-9]+)> application ([0-9]+) B, whole session peak ([0-9]+) B, handler ran ([0-9]+)$/\1 \2 \3 \4/p')
read -r _ app1 peak1 ran1 <<<"$(printf '%s\n' "$cap" | awk '$1 == 1')"
read -r _ app8 peak8 ran8 <<<"$(printf '%s\n' "$cap" | awk '$1 == 8')"
if [ -z "${peak1:-}" ] || [ -z "${peak8:-}" ]; then
    fail "no 'capacity:' lines for Timers<1> and Timers<8> from fwq -- the comparison did not run or its lines were reworded"
else
    saved=$((peak8 - peak1)); table=$((app8 - app1))
    printf '%s\n' "$out" | sed -n 's/^capacity: tables /stack: capacity: tables on the target (record): /p'
    echo "stack: capacity: one timer slot $peak1 B, eight $peak8 B: $saved B of stack saved (floor 1); the applications are $app1 B and $app8 B, $table B apart (want $((7 * SLOT)): seven slots of $SLOT B)"
    [ "$ran1" -eq 25 ] && [ "$ran8" -eq 25 ] || fail "the capacity sessions ran their handlers $ran1 and $ran8 times, expected 25 each -- the peaks priced nothing"
    [ "$table" -eq $((7 * SLOT)) ] || fail "the one-slot and eight-slot applications are $app1 B and $app8 B, $table B apart, expected $((7 * SLOT)) (seven slots of $SLOT B) -- the timer table's size does not follow its capacity"
    [ "$saved" -ge 1 ] || fail "a one-slot timer table used $peak1 B of stack against $peak8 B for eight slots: $saved B saved, expected a lower peak"
fi

# The frame driver (M92/T92.30, docs/seams-decision.md §2). fwq runs the
# gate's session -- eight steps through fulgurite::driver::Driver with
# the fixture's host parts -- and prints its fold, frames, commands and
# handled count. The fixture's own host build prints the same line: that
# build is the `no_std` core, so both sides take the core's square root,
# where a std build may take std's. Equal lines mean the device's
# arithmetic produced the stream the host's did. qemu exits 1 unless the
# session landed, so an equal pair of lines is not two no-ops.
dev_line=$(printf '%s\n' "$out" | grep -E '^driver: session fold ')
host_out=$(cargo run -q -p embedded --bin embedded 2>&1) || fail "the fixture's host build did not run: $host_out"
host_line=$(printf '%s\n' "$host_out" | grep -E '^driver: session fold ')
if [ -z "$dev_line" ] || [ -z "$host_line" ]; then
    fail "no 'driver: session' line from fwq ('$dev_line') or from the host build ('$host_line') -- the session did not run or its line was reworded"
else
    echo "stack: driver, under qemu:  ${dev_line#driver: }"
    echo "stack: driver, on the host: ${host_line#driver: }"
    [ "$dev_line" = "$host_line" ] || fail "the driver's session differs between the device and the host build of the same no_std core"
fi
# What a driver frame costs in stack, beside the hand-assembled one: a
# record. No gated firmware runs on the driver (T92.30's kill fired on
# .text; docs/results-embedded.md, "The frame driver, on a firmware").
drv=$(printf '%s\n' "$out" | sed -nE 's/^driver: cold frame ([0-9]+) B on the driver, ([0-9]+) B by hand \(model ([0-9]+); a record\)$/\1 \2 \3/p')
if [ -z "$drv" ]; then
    fail "no 'driver: cold frame' line from fwq -- its line was reworded"
else
    read -r dframe hframe dmodel <<<"$drv"
    echo "stack: driver: a cold frame is $dframe B on the driver and $hframe B by hand, $((dframe - hframe)) B apart (model $dmodel, budget $BUDGET; a record)"
fi

# The device canvas (M92/T92.41, docs/seams-decision.md §6). fwq paints
# the interactive tree through fulgurite-device into an 8-row line buffer
# of RGB565, thirty bands, and prints a fold of every pixel it would send
# a panel. The host build prints the same line (`host_out`, above): the
# canvas takes the core's square root on a host as on the device, so
# equal lines are the device's arithmetic producing the host's pixels.
# The setup is held before the comparison: pixels were inked, and the
# whole panel was sent.
band_dev=$(printf '%s\n' "$out" | grep -E '^band: frame fold ')
band_host=$(printf '%s\n' "$host_out" | grep -E '^band: frame fold ')
if [ -z "$band_dev" ] || [ -z "$band_host" ]; then
    fail "no 'band:' line from fwq ('$band_dev') or from the host build ('$band_host') -- the device canvas did not run or its line was reworded"
else
    echo "stack: device canvas, under qemu:  ${band_dev#band: }"
    echo "stack: device canvas, on the host: ${band_host#band: }"
    read -r sent inked text <<<"$(printf '%s\n' "$band_dev" | sed -nE 's/.* ([0-9]+) px sent, ([0-9]+) inked, ([0-9]+) of them text, .*/\1 \2 \3/p')"
    [ "${sent:-0}" -eq 76800 ] || fail "the device canvas sent ${sent:-no} px under qemu, expected the panel's 76800"
    [ "${inked:-0}" -gt 0 ] || fail "the device canvas inked ${inked:-no} px under qemu -- a frame in which nothing was drawn compares equal to anything"
    # M92/T92.42: the labels are drawn, from the baked face in flash. The
    # count is what the frame inks over the same frame with no text
    # painter; 0 is a frame of shapes, which is what this drew until then.
    [ "${text:-0}" -gt 0 ] || fail "the device canvas drew ${text:-no} px of text under qemu -- the baked face's labels are not in the frame"
    [ "$band_dev" = "$band_host" ] || fail "the device canvas's pixels differ between the device and the host build of the same no_std crates"
fi

# A partial update (M92/T92.43, R-g-emb-4): fwq runs the device tree's
# session -- the first frame, the bound label changed, the caret shown, a
# still frame -- through `Recording` over `Streaming` into the device
# canvas, sending only the damage, and prints what each step sent and a
# full repaint of the frame it ended on. The host build prints the same
# five lines (`host_out`, above), and the panel's memory equalling the
# repaint is fixtures/embedded/tests/partial.rs's, on the host. Here,
# each printed beside its bound (the kill of docs/plan-goal-fixes-d06e7bec.md
# T92.43, confirmed by the owner 2026-11-17):
#   * the label change sends at most 10% of the panel's 76,800 px, and
#     more than 0 (a change that sent nothing compares equal to anything);
#   * the tree, the session's `InputState` and `Boundaries` (M96/T96.18,
#     R-j-embedded-4), `Streaming<N>` and the line buffer, ON THIS TARGET (the
#     sixth line, which the host's pointers would double), at most the
#     24 KB RAM row of docs/results-embedded.md;
#   * each update's stack, by the `stack:` lines above, at most 4 KB.
#   * the caret toggle, one command more, the same 10% (M92/T92.66,
#     R-g-close-48: `Streaming` answered a length change with
#     `Damage::All`, the whole panel, until then).
part_dev=$(printf '%s\n' "$out" | grep -E '^partial: ' | head -5)
part_host=$(printf '%s\n' "$host_out" | grep -E '^partial: ' | head -5)
part_ram=$(printf '%s\n' "$out" | sed -nE 's/^partial: RAM .* = ([0-9]+) B, a ([0-9]+)-node tree \(bound ([0-9]+)\)$/\1 \2 \3/p')
if [ "$(printf '%s\n' "$part_dev" | grep -c .)" -ne 5 ] || [ "$(printf '%s\n' "$part_host" | grep -c .)" -ne 5 ]; then
    fail "no five 'partial:' lines from fwq or from the host build -- the partial update did not run or its lines were reworded"
else
    printf '%s\n' "$part_dev" | sed 's/^partial: /stack: partial update, under qemu: /'
    [ "$part_dev" = "$part_host" ] || {
        fail "the partial update differs between the device and the host build of the same no_std crates:"
        diff <(printf '%s\n' "$part_host") <(printf '%s\n' "$part_dev") | sed 's/^/    /' >&2
    }
    label_px=$(printf '%s\n' "$part_dev" | sed -nE 's/^partial: label change: damage ([a-z]+), .* bands, ([0-9]+) px sent of ([0-9]+), .*/\1 \2 \3/p')
    read -r lkind lpx lpanel <<<"$label_px"
    if [ -z "${lpx:-}" ]; then
        fail "no 'partial: label change' line to read"
    else
        lbound=$((lpanel / 10))
        echo "stack: partial update: a label change sent $lpx px of $lpanel, damage $lkind (bound $lbound, 10% of the panel)"
        [ "$lkind" = regions ] || fail "the label change's damage was '$lkind', not a set of regions"
        [ "$lpx" -gt 0 ] || fail "the label change sent no pixel -- the setup did not happen"
        [ "$lpx" -le "$lbound" ] || fail "the label change sent $lpx px, over 10% of the panel ($lbound): T92.43's kill"
    fi
    caret_px=$(printf '%s\n' "$part_dev" | sed -nE 's/^partial: caret toggle: damage ([a-z]+), .* bands, ([0-9]+) px sent of ([0-9]+), .*/\1 \2 \3/p')
    read -r ckind cpx cpanel <<<"$caret_px"
    if [ -z "${cpx:-}" ]; then
        fail "no 'partial: caret toggle' line to read"
    else
        cbound=$((cpanel / 10))
        echo "stack: partial update: the caret shown sent $cpx px of $cpanel, damage $ckind (bound $cbound, 10% of the panel)"
        [ "$ckind" = regions ] || fail "the caret's damage was '$ckind', not a set of regions (R-g-close-48)"
        [ "$cpx" -le "$cbound" ] || fail "the caret shown sent $cpx px, over 10% of the panel ($cbound) (R-g-close-48)"
    fi
fi
if [ -z "$part_ram" ]; then
    fail "no 'partial: RAM' line from fwq"
else
    # **Judged against its own row, stated for the tree it measures**
    # (M96/T96.18, R-j-embedded-6; the owner's Q6). It was judged against
    # "the 24 KB RAM row", which is a 100-node tree's and which that tree
    # alone fills; this session is the device tree's. The row is read from
    # the doc, its node count must be the tree's the line names, and the
    # bound is the row's, not the one the line prints.
    read -r ram rnodes rbound <<<"$part_ram"
    prow=$(python3 - "$DOC" <<'PY'
import re, sys
m = re.search(r"^\| RAM, a partial update of the ([0-9]+)-node device tree \| \*\*≤ ([0-9]+) KB\*\*", open(sys.argv[1], encoding="utf-8").read(), re.M)
print(f"{m.group(1)} {int(m.group(2)) * 1024}" if m else "")
PY
)
    read -r row_nodes row_bound <<<"$prow"
    if [ -z "${row_bound:-}" ]; then
        fail "no 'RAM, a partial update of the N-node device tree' threshold row in $DOC -- the partial session has no row of its own (R-j-embedded-6)"
    else
        echo "stack: partial update: tree, session, Streaming and line buffer $ram B for the $rnodes-node device tree on the target (its own row: $row_nodes nodes, bound $row_bound; the line printed $rbound)"
        [ "$rnodes" = "$row_nodes" ] || fail "the partial session measures a $rnodes-node tree, and its row in $DOC is stated for $row_nodes nodes"
        [ "$ram" -le "$row_bound" ] || fail "a partial update holds $ram B of RAM on the target, over its $row_bound B row: T92.43's kill"
    fi
fi
# **The RAM row on a 100-node tree, structs included** (M95/T95.29,
# R-h-embedded-1, D3): `embedded::sizes::RAM_100`, asserted at compile
# time on the target and printed by fwq because a `const` cannot print.
# Judged here against the row's 24 KB itself, not the bound the line
# names, so a reporter that printed a wider bound is still held to it.
ram100=$(printf '%s\n' "$out" | sed -nE 's/^ram: a ([0-9]+)-node tree, structs ([0-9]+) B \+ [0-9]+ x ([0-9]+) B = ([0-9]+) B \(bound ([0-9]+)\)$/\1 \2 \3 \4 \5/p')
if [ -z "$ram100" ]; then
    fail "no 'ram: a 100-node tree' line from fwq"
else
    read -r rn rs rp rt rb <<<"$ram100"
    echo "stack: RAM, a $rn-node tree on the target: structs $rs B + $rn x $rp B = $rt B (bound 24576, the RAM row; fwq said $rb)"
    [ "$rn" -eq 100 ] || fail "the RAM row's tree is $rn nodes, not 100"
    [ "$rt" -le 24576 ] || fail "a 100-node tree holds $rt B of RAM on the target, over the 24 KB row (R-h-embedded-1)"
fi
# The dev profile, recorded: not the budget's profile (§2.6).
if dev=$(firmware_build_one fwq); then
    dout=$(run "$dev")
    printf '%s\n' "$dout" | grep -E '^(calibrate|stack|sweep):' | sed 's/^/  dev (record, not gated)| /'
else
    fail "the dev fwq did not build"
fi

exit "$rc"
