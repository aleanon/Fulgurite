# M98/T98.4's index half, rule 13 (tier: build): an override that does not
# fire its own name is named.
CHECK='cargo test -q -p fulgurite-source-index --test hostile_hooks'
EXPECT='`Hostile::content_absent` is overridden but does not call `fire\("content_absent"\)`'
plant() {
    replace crates/fulgurite-shell/tests/session_guard.rs '        fire("content_absent");' '        fire("clips_children");'
}
