# M80/T80.0: scripts/check_text.sh's default ceiling and the budget row of
# docs/results-embedded.md are one number stated twice, so the script
# reads the row and refuses a disagreement. Planting the row back at the
# 80 KB it held on `release` before D15 (docs/plan-goal-fixes-d06e7bec.md
# §4: 46 KB on the `size` profile) must fail that check by name, with
# both numbers printed.
CHECK='./scripts/check_text.sh'
EXPECT='ceiling: the default 47104 B disagrees with docs/results-embedded.md.s budget row \(81920 B\)'
plant() {
    replace docs/results-embedded.md \
        '| Framework `.text` | **≤ 46 KB** |' \
        '| Framework `.text` | **≤ 80 KB** |'
}
