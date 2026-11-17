# M91/T91.0: `fixed` against a commit that does not exist is a claim
# nobody can check. A SHA that `git cat-file -e` cannot resolve is named.
CHECK='python3 scripts/check_review_ledger.py m91 --repo ../../..'
EXPECT='line [0-9]+ \(R-core-event-2\): SHA `deadbee` does not resolve to a commit'
plant() {
    replace docs/plan-review-fixes-26ff183.md \
        '| R-core-event-2 | S1 | — | fixed | `552212d` |' \
        '| R-core-event-2 | S1 | — | fixed | `deadbee` |'
}
