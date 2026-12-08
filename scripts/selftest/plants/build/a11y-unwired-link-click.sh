# M99/T99.7, R-n-close-5 (tier: build, it runs the action gate). A
# paragraph's link advertised Click with no `on_link` to run, as an
# unwired `Video` advertised its seek: M92/T92.99's rule for `Button`,
# missed by its siblings. With the guard deleted, the unwired fixture's
# link is a refused advertised action, by name.
CHECK='cargo test -q -p fulgurite-shell --features a11y,session --test a11y_actions_land every_advertised'
EXPECT='refused: unwired: Link 0x[0-9a-f]+ \(in #\) Click'
plant() {
    replace crates/fulgurite-widgets/src/rich.rs '            if self.on_link.is_some() {
                c.add_action(fulgurite::observe::accesskit::Action::Click);
            }' '            c.add_action(fulgurite::observe::accesskit::Action::Click);'
}
