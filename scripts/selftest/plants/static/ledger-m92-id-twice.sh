# M92/T92.0: a finding listed twice can be `fixed` in one row and `open` in
# the other. A second R-g-frame-4 row in M92's appendix must be refused,
# naming both rows.
CHECK='python3 scripts/check_review_ledger.py m92 --repo ../../..'
EXPECT='line [0-9]+ \(R-g-frame-4\): R-g-frame-4 is listed twice \(also line [0-9]+\)'
plant() {
    # After R-g-frame-6's row, whatever its status: anchored on the id.
    sub docs/plan-goal-fixes-d06e7bec.md \
        '^(\| R-g-frame-6 \|.*)$' \
        '\1\n| R-g-frame-4 | S3 | T92.62 | open | core-frame-path |'
}
