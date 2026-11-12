# M91, R-l-34: windows-rss printed "FIRES" for K89b and exited 0, so `just
# live` passed with the shared GPU context undone. With the judge's exit
# removed, the selftest's separate-context launches (T89.9's, a GPU share of
# 100%) must be accepted -- and named.
CHECK='./scripts/windows_rss.sh --selftest'
EXPECT='judge .*/separate -> ok \(want refused\)'
plant() {
    replace scripts/windows_rss.sh 'if share_ratio >= 0.5:' 'if False:'
}
