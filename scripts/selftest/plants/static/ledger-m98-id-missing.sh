# M98: the ledger script holds a seventh pair, the review at f0cbf519 (R7)
# and its plan. Dropping R-m-shell-1's row must name the id and where this
# pair's results doc defines it.
CHECK='python3 scripts/check_review_ledger.py m98 --repo ../../..'
EXPECT='R-m-shell-1 \(defined at docs/results-review-f0cbf519\.md:[0-9]+\) is in no ledger row'
plant() {
    drop_lines docs/plan-review-fixes-f0cbf519.md '| R-m-shell-1 |'
}
