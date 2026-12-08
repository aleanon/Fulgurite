# M99/T99.18, R-n-reload-5 (tier: build): a `for` over the answer that binds
# no item reads nothing, so it is a discard, not a use.
CHECK='cargo test -q -p fulgurite-source-index --test dispatch_answers'
EXPECT='lib\.rs:[0-9]+: `swap_step` discards what `set_shaders` answered \(a `for` with an empty body or an unbound item\)'
plant() {
    replace crates/fulgurite-winit/src/lib.rs '                for line in backend.set_shaders(slot.session.shaders()) {
                    if !refused.contains(&line) {
                        refused.push(line);
                    }
                }' '                for _ in backend.set_shaders(slot.session.shaders()) {
                    refused.push(String::new());
                }'
}
