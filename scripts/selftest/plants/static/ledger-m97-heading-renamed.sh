# M97: the review's own 41 area ids are read under "Findings by area".
# Renamed, the parser finds only the critic's one, and the pair's floor
# (42, the review's own count) must refuse it, printing the count beside
# the bound. (Once section 7 outgrows the floor, expect the first
# section-4 row's "is not a finding" instead.)
CHECK='python3 scripts/check_review_ledger.py m97 --repo ../../..'
EXPECT='docs/results-review-a24949d4\.md: only [0-9]+ finding ids defined \(bound >= 42\)'
plant() {
    replace docs/results-review-a24949d4.md \
        '## 4. Findings by area' \
        '## 4. What each area found'
}
