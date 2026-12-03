# M96: the review's own 35 ids are read under "Findings by area". Renamed,
# the parser finds only the critic's two, and the pair's floor (37, the
# review's own count) must refuse it, printing the count beside the bound.
# (Once section 7 outgrows the floor, as M94's did, expect the first
# section-4 row's "is not a finding" instead.)
CHECK='python3 scripts/check_review_ledger.py m96 --repo ../../..'
EXPECT='docs/results-review-c2108d4e\.md: only [0-9]+ finding ids defined \(bound >= 37\)'
plant() {
    replace docs/results-review-c2108d4e.md \
        '## 4. Findings by area' \
        '## 4. What each area found'
}
