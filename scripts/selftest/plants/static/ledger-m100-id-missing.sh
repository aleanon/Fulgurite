# M100: the ledger script holds a ninth pair, the review at fc924cb5 (R9)
# and its plan. Dropping R-o-critic-1's row must name the id and where this
# pair's results doc defines it (under "The critic", not "Findings by area").
CHECK='python3 scripts/check_review_ledger.py m100 --repo ../../..'
EXPECT='R-o-critic-1 \(defined at docs/results-review-fc924cb5\.md:[0-9]+\) is in no ledger row'
plant() {
    drop_lines docs/plan-review-fixes-fc924cb5.md '| R-o-critic-1 |'
}
