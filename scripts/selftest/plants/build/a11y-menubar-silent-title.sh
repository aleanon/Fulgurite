# M99/T99.7, R-n-close-6 (tier: build, it runs the action gate). A closed
# menu bar's Increment and Decrement move its roving title, which was
# published nowhere, so the platform's steps changed nothing it could
# read. With the title's publication deleted, the catalogue's MenuBar
# Increment is a missed advertised action, by name.
CHECK='cargo test -q -p fulgurite-shell --features a11y,session --test a11y_actions_land every_advertised'
EXPECT='missed: catalogue: MenuBar 0x[0-9a-f]+ \(in #MenuBar\) Increment'
plant() {
    replace crates/fulgurite-widgets/src/menu.rs '            if k == self.title {
                c.set_selected(true);
                node.set_active_descendant(cid);
            }' ''
}
