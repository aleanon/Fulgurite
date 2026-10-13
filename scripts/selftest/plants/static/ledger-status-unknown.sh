# M91/T91.0: the status cell is one word from a closed set, so `done` (or
# `fixed, mostly`) cannot stand in for a status the ledger rules know.
CHECK='python3 scripts/check_review_ledger.py --repo ../../..'
EXPECT='line [0-9]+ \(R-core-pass-3\): status `done` is not one of'
plant() {
    replace docs/plan-review-fixes-26ff183.md \
        '| R-core-pass-3 | S2 | T91.11 | open |  |' \
        '| R-core-pass-3 | S2 | T91.11 | done |  |'
}
