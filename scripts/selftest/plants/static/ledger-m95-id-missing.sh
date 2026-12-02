# M95: the ledger script holds a fourth pair, the review at 7536906f (R4)
# and its plan. Dropping R-i-shell-1's row must name the id and where this
# pair's results doc defines it.
CHECK='python3 scripts/check_review_ledger.py m95 --repo ../../..'
EXPECT='R-i-shell-1 \(defined at docs/results-review-7536906f\.md:[0-9]+\) is in no ledger row'
plant() {
    drop_lines docs/plan-review-fixes-7536906f.md '| R-i-shell-1 |'
}
