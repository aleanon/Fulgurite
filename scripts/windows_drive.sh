#!/usr/bin/env bash
# M89 (docs/plan-windows.md): more than one window, through ONE agent
# port -- `just windows-drive`. Each phase is `scripts/windows_drive.py`'s.
#
# Phase 1 (T89.2) is one window, examples/counter-window, under both
# strategies: `app.windows` lists [1], a request naming `"window": 7` is
# -32602 naming `app.windows`, a click naming `"window": 1` lands and its
# reply names window 1, and `app.quit` exits 0 in under 2 s (the
# launcher's `--stop quit`). It inverts T89.0's phase 0, which pinned the
# one-window router.
#
# Phase 2 (T89.3) is examples/two-windows, under both strategies: a row
# opens a detail window answered inside the drain, the detail's counter is
# reached by the agent's `window` member and by a real XTest click, the
# detail paints its RTL label with its own program's stack, the process
# listens on one port, a panic in the detail is shown there while the list
# answers, three kinds of close each leave the list answering, and closing
# the list ends the process with status 0. Built with `reload` so a
# release window catches the detail's panic (M36), and `shaping` for the
# detail's `Shaping::Complex`; XTest needs python3-xlib, a prerequisite.
#
# Phase 3 (T89.4) is examples/two-windows again, under both strategies:
# each row's detail shows the row posted to it (`Request::Post`), a post
# reaches an idle detail and is drawn on its next frame with no input to
# it, and a post to a closed window is dropped and counted.
#
# Phase 4 (T89.5) is examples/two-windows again, under both strategies: a
# request is answered by the window it was drained from -- the detail's
# screenshot is the detail's pixels, not the list's, and `app.imeArea`
# answers each window's own caret.
#
# Phase 5 (T89.6) is examples/daemon, under both strategies: a program
# with no window. The launcher's identity check passes with none open; its
# 120 ms deadline ticks with nothing reading it; it opens its panel at tick
# 10 and closes it at 20 without ending; a windowless KeyOutcome::Quit is
# ignored with one stderr line; and Request::Quit at tick 40 exits 0.
#
# **Each leg names the process it drove** (M42/T42.2): through
# `scripts/live/launch.py`. Needs a display; skips with exit 77 without
# one (M43 §2). Opens one window per leg (scripts/drive_window.sh places
# it on the monitor the user is not reading, without focus).
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
. scripts/drive_window.sh  # live windows on the monitor the user is not reading
LAUNCH="python3 scripts/live/launch.py --script windows-drive"
$LAUNCH --display-only || exit $?

# Every leg's binary first (M102/T102.13, R-g-close-52): a build between
# legs compiled whatever the tree held by then.
LEG_SCRIPT=windows-drive . scripts/live/leg_bins.sh
leg_bin counter-everything target/release/counter-window -- --release -q -p counter-window --features agent,everything
leg_bin counter-boundaries target/release/counter-window -- --release -q -p counter-window --features agent
leg_bin two-everything target/release/two-windows -- --release -q -p two-windows --features agent,reload,everything
leg_bin two-boundaries target/release/two-windows -- --release -q -p two-windows --features agent,reload
leg_bin daemon-everything target/release/daemon -- --release -q -p daemon --features agent,everything
leg_bin daemon-boundaries target/release/daemon -- --release -q -p daemon --features agent

for leg in everything boundaries; do
    echo "== phase 1: counter-window, one window, $leg =="
    case "$leg" in
    everything)
        strategy=Everything ;;
    boundaries)
        strategy=Boundaries ;;
    esac
    $LAUNCH --leg "phase1-$leg" --exe "$LEG_BINS/counter-$leg" \
        --expect-strategy "$strategy" --expect-features "" --stop quit \
        -- python3 scripts/windows_drive.py {port} 1
done

for leg in everything boundaries; do
    echo "== phase 2: two-windows, $leg =="
    case "$leg" in
    everything)
        strategy=Everything ;;
    boundaries)
        strategy=Boundaries ;;
    esac
    # The drive's last step closes the primary, so the process exits by
    # itself (`--expect-exit 0`); its one panic is the detail's, on purpose.
    $LAUNCH --leg "phase2-$leg" --exe "$LEG_BINS/two-$leg" \
        --expect-strategy "$strategy" --expect-features shaping,reload \
        --expect-exit 0 --expect-panics 1 \
        -- python3 scripts/windows_drive.py {port} 2
done

for leg in everything boundaries; do
    echo "== phase 3: two-windows, posts, $leg =="
    case "$leg" in
    everything)
        strategy=Everything ;;
    boundaries)
        strategy=Boundaries ;;
    esac
    $LAUNCH --leg "phase3-$leg" --exe "$LEG_BINS/two-$leg" \
        --expect-strategy "$strategy" --expect-features shaping,reload --stop quit \
        -- python3 scripts/windows_drive.py {port} 3
done

for leg in everything boundaries; do
    echo "== phase 4: two-windows, per-window answers, $leg =="
    case "$leg" in
    everything)
        strategy=Everything ;;
    boundaries)
        strategy=Boundaries ;;
    esac
    $LAUNCH --leg "phase4-$leg" --exe "$LEG_BINS/two-$leg" \
        --expect-strategy "$strategy" --expect-features shaping,reload --stop quit \
        -- python3 scripts/windows_drive.py {port} 4
done

for leg in everything boundaries; do
    echo "== phase 5: daemon, no window, $leg =="
    case "$leg" in
    everything)
        strategy=Everything ;;
    boundaries)
        strategy=Boundaries ;;
    esac
    # The daemon ends itself at tick 40 (`Request::Quit`): `--expect-exit 0`.
    $LAUNCH --leg "phase5-$leg" --exe "$LEG_BINS/daemon-$leg" \
        --expect-strategy "$strategy" --expect-features "" --expect-exit 0 \
        -- python3 scripts/windows_drive.py {port} 5
done

# ...and with no endpoint at all it still runs to its own Quit: nothing but
# the window crate asks for its first frame, and a daemon nobody drives
# never ticked until that was found (T89.6, What building found).
#
# "Runs to its own Quit" is a run time, not an exit status (M91, R-l-35).
# This leg has no drive, so exit 0 within 10 s was all it asserted, and a
# daemon whose loop returned at once passed it. Its Quit is at tick
# QUIT_AT of PERIOD_MS each (examples/daemon/src/lib.rs, read here so the
# floor follows them): the process must have lived nine tenths of that.
echo "== phase 5: daemon, no agent, runs to its own Request::Quit =="
period_ms=$(sed -nE 's/^pub const PERIOD_MS: f64 = ([0-9.]+);.*/\1/p' examples/daemon/src/lib.rs)
quit_at=$(sed -nE 's/^pub const QUIT_AT: u64 = ([0-9]+);.*/\1/p' examples/daemon/src/lib.rs)
floor=$(LC_ALL=C awk -v p="$period_ms" -v q="$quit_at" 'BEGIN { printf "%.2f", p * q * 0.9 / 1000 }')
echo "  ..  setup: Request::Quit at tick ${quit_at:-?} x ${period_ms:-?} ms; floor $floor s (nine tenths)"
LC_ALL=C awk -v f="$floor" 'BEGIN { exit !(f >= 1.0) }' || {
    echo "windows-drive: FAIL -- setup: the daemon's quit time read as $floor s (QUIT_AT '$quit_at', PERIOD_MS '$period_ms'), so the floor bounds nothing"
    exit 1
}
$LAUNCH --leg "phase5-noagent" --exe "$LEG_BINS/daemon-boundaries" --no-agent \
    --stop wait --timeout 10 --expect-exit 0 --min-run "$floor"

echo "windows-drive: phase 1 passed under both strategies (app.windows [1], \"window\": 7 refused, \"window\": 1 clicks, app.quit exits 0); phase 2 passed under both (open, route, shape, one port, panic, close); phase 3 passed under both (posts: the clicked row, an idle target, a closed target); phase 4 passed under both (a screenshot and an IME area answered by their own window); phase 5 passed under both (a daemon: ticks unobserved, opens and closes its panel, ignores a windowless Quit key, ends on Request::Quit, with or without an endpoint)"
