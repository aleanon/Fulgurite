# M98/T98.4's index half, rule 13 (tier: build, it compiles the index): a
# hook the hostile widget leaves to its provided body is named.
CHECK='cargo test -q -p fulgurite-source-index --test hostile_hooks'
EXPECT='`Node::is_modal` is a hook a widget writes and `Hostile` leaves it'
plant() {
    sub crates/fulgurite-shell/tests/session_guard.rs '^    fn is_modal\(&self\) -> bool \{\n        fire\("is_modal"\);\n        false\n    \}\n' ''
}
