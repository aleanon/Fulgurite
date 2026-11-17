# M91/T91.0: a finding that falls out of the ledger is a finding nobody
# fixes. Dropping R-lss-6's row must name the id and where it is defined.
# `--repo ../../..`: the copy is a one-commit repository of its own, so the
# ledger's SHAs resolve in the real tree it was copied from.
CHECK='python3 scripts/check_review_ledger.py m91 --repo ../../..'
EXPECT='R-lss-6 \(defined at docs/results-review-26ff183\.md:[0-9]+\) is in no ledger row'
plant() {
    # The id's cell alone: the rest of the row changes as the ledger fills.
    drop_lines docs/plan-review-fixes-26ff183.md '| R-lss-6 |'
}
