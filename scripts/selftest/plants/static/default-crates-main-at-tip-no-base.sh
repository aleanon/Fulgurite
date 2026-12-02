# M95/T95.12 (R-i-gates-1, Q4): with `main` at the commit under test and no
# milestone base the history knows, K2 has nothing to compare a committed
# leak with. It must refuse, never fall back to HEAD^ (which at HEAD reads
# delta 0 against a parent that may already hold the leak). The copy's
# AGENT.md names real SHAs the copy's history lacks, so none resolves.
CHECK='./scripts/check_default_crates.sh'
EXPECT='no milestone base'
plant() {
    write planted-later.txt "a commit main then contains" &&
    git add planted-later.txt && git commit -qm "planted: a later commit" &&
    git branch -f main HEAD
}
applied() {
    [ "$(git merge-base HEAD main)" = "$(git rev-parse HEAD)" ]
}
