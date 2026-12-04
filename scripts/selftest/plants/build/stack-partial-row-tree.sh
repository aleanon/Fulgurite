# M96/T96.18 (R-j-embedded-6, the owner's Q6): the partial session was
# judged against the 100-node tree's RAM row, which that tree alone fills.
# It has a row of its own now, stated for the tree it measures; a row that
# names another tree must be refused by name.
CHECK='./scripts/check_stack.sh'
EXPECT='the partial session measures a [0-9]+-node tree, and its row in docs/results-embedded.md is stated for 100 nodes'
plant() {
    replace docs/results-embedded.md \
        '| RAM, a partial update of the 12-node device tree | **≤ 24 KB** |' \
        '| RAM, a partial update of the 100-node device tree | **≤ 24 KB** |'
}
