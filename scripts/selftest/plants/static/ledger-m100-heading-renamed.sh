# M100: R9's 38 area ids are read under "Findings by area". Renamed, the
# parser finds only R-o-critic-1, and the pair's floor (39, R9's count)
# must refuse it, printing the count beside the bound. (Once section 7
# outgrows the floor, expect the first section-4 row's "is not a finding"
# instead.)
CHECK='python3 scripts/check_review_ledger.py m100 --repo ../../..'
EXPECT='docs/results-review-fc924cb5\.md: only [0-9]+ finding ids defined \(bound >= 39\)'
plant() {
    replace docs/results-review-fc924cb5.md \
        '## 4. Findings by area' \
        '## 4. What each area found'
}
