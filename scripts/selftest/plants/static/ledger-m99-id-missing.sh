# M99: the ledger script holds an eighth pair, the targeted round at
# a78486f0 (R8) and its plan. Dropping R-n-shell-1's row must name the id
# and where this pair's results doc defines it.
CHECK='python3 scripts/check_review_ledger.py m99 --repo ../../..'
EXPECT='R-n-shell-1 \(defined at docs/results-review-a78486f0\.md:[0-9]+\) is in no ledger row'
plant() {
    drop_lines docs/plan-review-fixes-a78486f0.md '| R-n-shell-1 |'
}
