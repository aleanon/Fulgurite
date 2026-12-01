# M94: the ledger script holds a third pair, the review at 282f4ac4 and its
# plan. Dropping R-h-text-2's row must name the id and where THIS pair's
# results doc defines it.
CHECK='python3 scripts/check_review_ledger.py m94 --repo ../../..'
EXPECT='R-h-text-2 \(defined at docs/results-review-282f4ac4\.md:[0-9]+\) is in no ledger row'
plant() {
    # The id's cell alone: the rest of the row changes as the ledger fills.
    drop_lines docs/plan-review-fixes-282f4ac4.md '| R-h-text-2 |'
}
