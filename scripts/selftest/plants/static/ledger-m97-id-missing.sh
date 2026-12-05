# M97: the ledger script holds a sixth pair, the review at a24949d4 (R6)
# and its plan. Dropping R-k-shell-1's row must name the id and where this
# pair's results doc defines it.
CHECK='python3 scripts/check_review_ledger.py m97 --repo ../../..'
EXPECT='R-k-shell-1 \(defined at docs/results-review-a24949d4\.md:[0-9]+\) is in no ledger row'
plant() {
    drop_lines docs/plan-review-fixes-a24949d4.md '| R-k-shell-1 |'
}
