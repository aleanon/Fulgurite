# M92/T92.0: the ids are read under headings named in the pair's table
# entry. If "Findings by area" is renamed, the parser finds only the
# critic's three (and whatever "Found while closing" holds), and a ledger
# checked against three ids would pass with 143 findings unaccounted for.
# The pair's floor (146, the review's own count) must refuse it, printing
# the count beside the bound.
CHECK='python3 scripts/check_review_ledger.py m92 --repo ../../..'
EXPECT='docs/results-review-d06e7bec\.md: only [0-9]+ finding ids defined \(bound >= 146\)'
plant() {
    replace docs/results-review-d06e7bec.md \
        '## 4. Findings by area' \
        '## 4. What each area found'
}
