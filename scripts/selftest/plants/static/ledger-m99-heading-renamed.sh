# M99: the round's own 27 area ids are read under "Findings by area".
# Renamed, the parser finds only the reopened R-i-platform-3, and the
# pair's floor (28, the round's own count with it) must refuse it, printing
# the count beside the bound. (Once section 8 outgrows the floor, expect
# the first section-4 row's "is not a finding" instead.)
CHECK='python3 scripts/check_review_ledger.py m99 --repo ../../..'
EXPECT='docs/results-review-a78486f0\.md: only [0-9]+ finding ids defined \(bound >= 28\)'
plant() {
    replace docs/results-review-a78486f0.md \
        '## 4. Findings by area' \
        '## 4. What each area found'
}
