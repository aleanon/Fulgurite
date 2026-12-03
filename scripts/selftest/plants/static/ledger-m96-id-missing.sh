# M96: the ledger script holds a fifth pair, the review at c2108d4e (R5)
# and its plan. Dropping R-j-shell-1's row must name the id and where this
# pair's results doc defines it.
CHECK='python3 scripts/check_review_ledger.py m96 --repo ../../..'
EXPECT='R-j-shell-1 \(defined at docs/results-review-c2108d4e\.md:[0-9]+\) is in no ledger row'
plant() {
    drop_lines docs/plan-review-fixes-c2108d4e.md '| R-j-shell-1 |'
}
