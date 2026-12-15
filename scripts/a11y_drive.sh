#!/usr/bin/env bash
# M54/T54.0: a screen reader is a user, so it gets a live gate
# (docs/plan-a11y-platform.md §0 rule 1, R15-F1).
#
# Walks the platform's accessibility bus (AT-SPI, through
# scripts/a11y_drive.py) for two windows, each launched through
# scripts/live/launch.py so the walk is about the process it names:
#
#   counter-window --features a11y   the GOOD INPUT: its own loop has
#                                    reached the bus since T7.5 (through
#                                    the shared adapter since T54.2), so
#                                    the walker is shown to see what is
#                                    there;
#   showcase --features agent        a `Program` application, the front
#                                    door since M32 -- on the bus since
#                                    T54.2 (it was absent: R15-F1); and
#                                    its AT-SPI actions are input
#                                    (M100/T100.35, `--input`): timed,
#                                    and a focus that changes nothing
#                                    presents nothing;
#   two-windows --features a11y      two windows of one process (M89/T89.3):
#                                    a frame each, each with its buttons.
#
# Needs a display and an AT-SPI bus: exits 77 without either, which
# `just live` counts as not run, never as a pass (M43 §2.2).
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
LAUNCH="python3 scripts/live/launch.py --script a11y-drive"
$LAUNCH --display-only || exit $?
python3 - <<'EOF' || exit $?
import sys
try:
    import gi
    gi.require_version("Atspi", "2.0")
    from gi.repository import Atspi
except (ImportError, ValueError) as e:
    print(f"a11y-drive: skip -- no AT-SPI bindings: {e}"); sys.exit(77)
if Atspi.get_desktop(0).get_child_count() == 0:
    print("a11y-drive: skip -- the AT-SPI desktop lists no applications"); sys.exit(77)
EOF

# Every leg's binary first (M102/T102.13, R-g-close-52): a build between
# legs compiled whatever the tree held by then.
cargo build --release -q -p counter-window --features a11y,agent
cargo build --release -q -p showcase --features agent
cargo build --release -q -p two-windows --features a11y,agent
$LAUNCH --leg counter-window --exe target/release/counter-window \
    -- python3 scripts/a11y_drive.py {port} --expect present --button "+1"

# The Program application (T54.2): on the bus through `run`'s shared
# adapter, opened on its Button entry so the three demo buttons are there
# to count and "Primary" to find. The entry is looked up by name, so a
# reordered catalogue does not open the wrong demo -- and in the binary's
# own list (`showcase --entries`), not `catalog.rs`'s text: the text counts
# an entry behind `#[cfg(feature = ..)]` that this build lacks, which opened
# the window one entry past Button, on a demo with no buttons (M83/T83.6).
# awk reads to the end: an early `exit` would break the binary's pipe.
entry=$(target/release/showcase --entries | awk -F'\t' '$1 == "Button" && !f {print NR - 1; f = 1}')
[ -n "$entry" ] || { echo "a11y-drive: FAIL -- no Button entry in the showcase catalogue" >&2; exit 1; }
$LAUNCH --leg showcase --exe target/release/showcase --arg "$entry" \
    -- python3 scripts/a11y_drive.py {port} --expect present --button Primary --input Primary --act Primary

# M89/T89.3 gate 6: two windows of one process, each with its own adapter
# -- a frame per window on the bus, each with its own window's buttons.
$LAUNCH --leg two-windows --exe target/release/two-windows --expect-features shaping \
    -- python3 scripts/a11y_drive.py {port} --expect present --open "#row2"

echo "a11y-drive: counter-window, showcase (a Program) and two-windows' two frames are on the bus, buttons matching the agent"
