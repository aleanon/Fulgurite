# M92/T92.0: a defect found while building or closing an M92 task is
# defined in the results doc's "Found while closing" section as
# `R-g-close-n`, and the checker must read that section. An id filed there
# with no row in the plan's appendix must be named with where it is
# defined; a checker that skips the section would define nothing there and
# stay silent. (M91's plant drops a real row. This pair's section may
# still be empty, so the plant files an id instead.)
CHECK='python3 scripts/check_review_ledger.py m92 --repo ../../..'
EXPECT='R-g-close-999 \(defined at docs/results-review-d06e7bec\.md:[0-9]+\) is in no ledger row'
plant() {
    grep -q '^## 7\. Found while closing$' docs/results-review-d06e7bec.md \
        || { echo "plant: no '## 7. Found while closing' heading" >&2; return 1; }
    # The section is the file's last, so an appended line lands inside it.
    append docs/results-review-d06e7bec.md '**R-g-close-999: a planted defect, filed with no ledger row**'
}
applied() {
    # The planted line is under the closing heading, not under a later one.
    awk '/^## /{h=$0} /^\*\*R-g-close-999:/{f=h} END{exit f !~ /Found while closing/}' \
        docs/results-review-d06e7bec.md
}
