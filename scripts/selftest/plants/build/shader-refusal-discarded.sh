# M99/T99.18, R-n-reload-5 (tier: build): the swap as it was, discarding
# what `Backend::set_shaders` answered, so a hot swap to WGSL that does not
# compile drew the fallback with no bar and `app.reloads` said nothing.
CHECK='cargo test -q -p fulgurite-source-index --test dispatch_answers'
EXPECT='lib\.rs:[0-9]+: `swap_step` discards what `set_shaders` answered \(`let _refused`\)'
plant() {
    replace crates/fulgurite-winit/src/lib.rs '                for line in backend.set_shaders(slot.session.shaders()) {
                    if !refused.contains(&line) {
                        refused.push(line);
                    }
                }' '                let _refused = backend.set_shaders(slot.session.shaders());'
}
