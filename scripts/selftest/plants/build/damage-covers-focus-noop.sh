# M100/T100.17, R-o-gates-5 (tier: build, it runs the damage gate). A
# no-op `Action::Focus` in dispatch: before the floors, a press earlier in
# the node's session had focused it, so every key step still ran and the
# gate stayed green. Family (b) now focuses on a fresh session and counts.
CHECK='cargo test -q -p fulgurite-shell --features agent,fonts --test damage_covers events_scale_1_a'
EXPECT='\(b\) chunk 0 at scale 1: nodes focused 0'
plant() {
    replace crates/fulgurite/src/pass.rs \
        '            input.focus = Some(node);
            input.focus_visible = true;
            return true;
        }
        // **"Show context menu" is a context request**' \
        '            let _ = node;
            return true;
        }
        // **"Show context menu" is a context request**'
}
