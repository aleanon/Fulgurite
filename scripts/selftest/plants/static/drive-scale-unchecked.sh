# M91/T91.59 (R-scripts-gates-3): widget-drive's scale-2 leg printed the
# window's scale and asserted nothing, so a window at 1 ran D6 at 1 and
# passed. With the comparison removed, the selftest's 1-against-2 case must
# be accepted -- and named.
CHECK='python3 scripts/drive/run.py --selftest-scale'
EXPECT='scale 1.0 against 2.0 -> ok \(want refused\)'
plant() {
    replace scripts/drive/run.py '    if float(got) != want:' '    if False:'
}
