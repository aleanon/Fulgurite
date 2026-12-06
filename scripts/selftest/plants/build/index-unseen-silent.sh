# M98/T98.7 (tier: build). The index stops reporting what it cannot read:
# a `macro_rules!` that writes an impl goes unreported, so a scan's blind
# spot would be a silence. The self-test must name it.
CHECK='cargo test -q -p fulgurite-source-index --test index'
EXPECT='the `macro_rules!` impl is not reported unseen'
plant() {
    replace tools/source-index/src/lib.rs 'if name == "macro_rules" && writes_impl(&m.mac.tokens) {' 'if name == "macro_rules" && writes_impl(&m.mac.tokens) && false {'
}
