# M98/T98.2, R-m-widgets-other-2 (tier: build, it runs the matrix).
# `Collapsible`'s disclosure arms without the target check: a `Collapse`
# aimed at the label the open section holds folds the section.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix bubble'
EXPECT='Bubble x Act\(Collapse\): [0-9]+ failures, first: .*Collapse action aimed at label .* taken by its ancestor collapsible'
plant() {
    replace crates/fulgurite-widgets/src/split.rs \
        'Event::Action { action: fulgurite::Action::Collapse, .. } if cx.target == cx.node && self.open => self.toggle(),' \
        'Event::Action { action: fulgurite::Action::Collapse, .. } if self.open => self.toggle(),'
}
