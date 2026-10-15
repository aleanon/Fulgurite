# M91/T91.53 (R-scripts-gates-5): K2 compared only HEAD with HEAD^ on a
# clean tree, so a leak committed one commit before the tip -- any
# non-closing commit of a milestone -- was never compared with anything
# that lacked it. The plant puts `main` at the copy's base, commits a
# default dependency on fulgurite-winit (serde_json resolves --locked
# --offline, so the count moves rather than cargo failing), then commits
# an unrelated file on top: the leak is in HEAD^, and HEAD^ vs HEAD is 0.
# The base must be `git merge-base HEAD main`. (run.sh's reset_copy
# deletes the planted branch.)
CHECK='./scripts/check_default_crates.sh'
EXPECT='crate count moved by [1-9][0-9]* against'
plant() {
    git branch -f main HEAD &&
    replace crates/fulgurite-winit/Cargo.toml \
        '[dependencies]' $'[dependencies]\nplanted-leak = { package = "serde_json", version = "1" }' &&
    git commit -qam "planted: a default dependency leaks" &&
    write planted-later.txt "a later commit that touches no manifest" &&
    git add planted-later.txt && git commit -qm "planted: a later commit"
}
applied() {
    git show HEAD^:crates/fulgurite-winit/Cargo.toml | grep -q planted-leak &&
    git diff --quiet HEAD^ HEAD -- ':(glob)**/Cargo.toml' Cargo.toml Cargo.lock &&
    [ "$(git merge-base HEAD main)" = "$(git rev-parse HEAD~2)" ]
}
