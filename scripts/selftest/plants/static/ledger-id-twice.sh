# M91/T91.0: a finding listed twice can be `fixed` in one row and `open` in
# the other. A second R-agent-7 row must be refused, naming both rows.
CHECK='python3 scripts/check_review_ledger.py m91 --repo ../../..'
EXPECT='line [0-9]+ \(R-agent-7\): R-agent-7 is listed twice \(also line [0-9]+\)'
plant() {
    # After R-agent-8's row, whatever its status: anchored on the id.
    sub docs/plan-review-fixes-26ff183.md \
        '^(\| R-agent-8 \|.*)$' \
        '\1\n| R-agent-7 | S3 | T91.3 | fixed | `33b8051` |'
}
