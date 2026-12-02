# M95: the review's own 49 ids are read under "Findings by area". Renamed,
# the parser finds only the critic's one, and the pair's floor (50, the
# review's own count) must refuse it, printing the count beside the bound.
# (M94's twin had to change once section 7 outgrew its floor; if M95's does,
# expect the first section-4 row's "is not a finding" instead.)
CHECK='python3 scripts/check_review_ledger.py m95 --repo ../../..'
EXPECT='docs/results-review-7536906f\.md: only [0-9]+ finding ids defined \(bound >= 50\)'
plant() {
    replace docs/results-review-7536906f.md \
        '## 4. Findings by area' \
        '## 4. What each area found'
}
