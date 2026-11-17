# M92/T92.0: the status cell of M92's appendix is one word from the same
# closed set as M91's, so `done` cannot stand in for a status the rules
# know.
CHECK='python3 scripts/check_review_ledger.py m92 --repo ../../..'
EXPECT='line [0-9]+ \(R-g-mem-1\): status `done` is not one of'
plant() {
    # Anchored on the id, not the row's text: the status moves as the
    # ledger fills (M91's plant stopped applying the day its row was fixed).
    sub docs/plan-goal-fixes-d06e7bec.md \
        '^(\| R-g-mem-1 \|[^|]*\|[^|]*\| )[a-z-]+( \|)' \
        '\1done\2'
}
