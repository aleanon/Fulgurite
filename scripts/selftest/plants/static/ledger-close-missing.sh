# M91/T91.80: a defect found while closing a group is defined in the
# results doc's "Found while closing" section, and the checker must read
# that section. Dropping R-close-1's row must name the id and where it is
# defined; a checker that skips the section would define nothing there and
# stay silent.
CHECK='python3 scripts/check_review_ledger.py m91 --repo ../../..'
EXPECT='R-close-1 \(defined at docs/results-review-26ff183\.md:[0-9]+\) is in no ledger row'
plant() {
    drop_lines docs/plan-review-fixes-26ff183.md '| R-close-1 | S2 | T91.80 |'
}
