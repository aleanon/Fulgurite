# M91/T91.0: the status cell is one word from a closed set, so `done` (or
# `fixed, mostly`) cannot stand in for a status the ledger rules know.
CHECK='python3 scripts/check_review_ledger.py m91 --repo ../../..'
EXPECT='line [0-9]+ \(R-core-pass-3\): status `done` is not one of'
plant() {
    # Anchored on the id, not the row's text: the row's status moves as
    # the ledger fills, and an exact-text anchor stopped applying the day
    # T91.11 fixed this finding (ci 146de8f: "edit did not apply").
    sub docs/plan-review-fixes-26ff183.md \
        '^(\| R-core-pass-3 \|[^|]*\|[^|]*\| )[a-z-]+( \|)' \
        '\1done\2'
}
