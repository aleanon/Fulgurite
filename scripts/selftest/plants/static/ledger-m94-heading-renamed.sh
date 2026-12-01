# M94: the ids are read under "Findings by area". Renamed, the parser finds
# none, and a ledger checked against nothing would pass with 45 findings
# unaccounted for. The pair's floor (45, the review's own count) must
# refuse it, printing the count beside the bound.
CHECK='python3 scripts/check_review_ledger.py m94 --repo ../../..'
EXPECT='docs/results-review-282f4ac4\.md: only [0-9]+ finding ids defined \(bound >= 45\)'
plant() {
    replace docs/results-review-282f4ac4.md \
        '## 4. Findings by area' \
        '## 4. What each area found'
}
