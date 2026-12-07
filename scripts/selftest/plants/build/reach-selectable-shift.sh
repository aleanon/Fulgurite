# M98/T98.20, R-m-widgets-text-3 (tier: build, it compiles the widgets'
# tests). A Selectable that answers its shifted arrows, Home and End and
# moves nothing: the reach column, with the exemption row gone, finds no
# key the control takes that changes its frame.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix -- --exact reach'
EXPECT='selectable #Selectable .*no key of .*alone or with Shift, was taken by the control and changed the frame'
plant() {
    replace crates/fulgurite-widgets/src/selectable.rs \
        '                self.caret = self.moved(*k);
                true' \
        '                let _ = k;
                false'
}
