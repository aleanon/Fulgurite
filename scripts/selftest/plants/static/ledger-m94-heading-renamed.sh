# M94: the ids are read under "Findings by area". Renamed, the parser finds
# none of the review's own 45, and a ledger checked without them would pass
# with 45 findings unaccounted for. Since M94d filed R-h-close-35 and on,
# section 7 alone defines more ids than the pair's floor (45), so the floor
# no longer fires; what refuses is every section-4 row now naming an id the
# results doc does not define. The plant expects the first of those, by name.
CHECK='python3 scripts/check_review_ledger.py m94 --repo ../../..'
EXPECT='R-h-frame-1\): R-h-frame-1 is not a finding in docs/results-review-282f4ac4\.md'
plant() {
    replace docs/results-review-282f4ac4.md \
        '## 4. Findings by area' \
        '## 4. What each area found'
}
