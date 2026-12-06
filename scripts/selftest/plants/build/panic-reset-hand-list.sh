# M98/T98.5, R-m-platform-1 (tier: build, it runs a test). The panic reset
# written as a hand list of fields, as it was, with every field but `held`:
# the field sweep names it, and the Enter held when the panic hit makes the
# first whole press after R an auto-repeat.
CHECK='cargo test -q -p fulgurite-shell --features session,fonts --test panic_queue held_keys'
EXPECT='`held` survived the panic reset: 3, want 0'
plant() {
    replace crates/fulgurite-shell/src/lib.rs \
        '        let kept = self.input;
        self.input = fulgurite::event::InputState {
            focus: kept.focus,
            focus_published: kept.focus_published,
            mods: kept.mods,
            focus_visible: kept.focus_visible,
            ..Default::default()
        };' \
        '        self.input.capture = None;
        self.input.pressed = None;
        self.input.hovered = None;
        self.input.hover_inner = None;
        self.input.swallow_release = false;
        self.input.press = None;
        self.input.clicks = 0;
        self.input.state_writes = Default::default();
        self.input.overlay_return = Default::default();
        self.input.pointer = None;'
}
