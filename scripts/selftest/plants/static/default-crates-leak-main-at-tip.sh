# M95/T95.12 (R-i-gates-1): when `main` already contains the commit under
# test -- every milestone close in this repository, and `just ci`'s
# worktree shares the refs -- `git merge-base HEAD main` is HEAD, and K2
# fell back to HEAD^: a leak one commit before the tip read delta 0. The
# plant commits the copy's base as a milestone's queue-entry base (the
# `**Base: `<sha>`**` marker AGENT.md carries, decided by Q4), commits a
# default dependency, an unrelated commit on top, then puts `main` at the
# tip. The base must be the marker's commit, never HEAD^.
CHECK='./scripts/check_default_crates.sh'
EXPECT='crate count moved by [1-9][0-9]* against'
plant() {
    append AGENT.md "- **M999 -- planted.** **Base: \`$(git rev-parse --short=12 HEAD)\`**" &&
    git commit -qam "planted: a milestone names its base" &&
    replace crates/fulgurite-winit/Cargo.toml \
        '[dependencies]' $'[dependencies]\nplanted-leak = { package = "serde_json", version = "1" }' &&
    git commit -qam "planted: a default dependency leaks" &&
    write planted-later.txt "a later commit that touches no manifest" &&
    git add planted-later.txt && git commit -qm "planted: a later commit" &&
    git branch -f main HEAD
}
applied() {
    git show HEAD^:crates/fulgurite-winit/Cargo.toml | grep -q planted-leak &&
    git diff --quiet HEAD^ HEAD -- ':(glob)**/Cargo.toml' Cargo.toml Cargo.lock &&
    [ "$(git merge-base HEAD main)" = "$(git rev-parse HEAD)" ]
}
