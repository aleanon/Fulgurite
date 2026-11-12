# M91, R-l-34: the poll for window 2's first present timed out in silence,
# so its VmRSS could be read before its surface existed. With the check
# removed, the selftest's stub whose second window never presents must be
# accepted -- and named.
CHECK='./scripts/windows_rss.sh --selftest'
EXPECT='windows_rss\.py [0-9]+ [0-9]+ stub 0\.3 -> ok \(want refused\)'
plant() {
    replace scripts/windows_rss.py 'if presents < 1:' 'if False:'
}
