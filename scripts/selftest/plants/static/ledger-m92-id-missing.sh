# M92/T92.0: the ledger script holds a second pair, the goal review at
# d06e7bec and its plan. A finding that falls out of that plan's appendix
# is a finding nobody fixes. Dropping R-g-frame-3's row must name the id
# and where THIS pair's results doc defines it -- a script still reading
# M91's headings defines none of these ids and cannot say so.
CHECK='python3 scripts/check_review_ledger.py m92 --repo ../../..'
EXPECT='R-g-frame-3 \(defined at docs/results-review-d06e7bec\.md:[0-9]+\) is in no ledger row'
plant() {
    # The id's cell alone: the rest of the row changes as the ledger fills.
    drop_lines docs/plan-goal-fixes-d06e7bec.md '| R-g-frame-3 |'
}
