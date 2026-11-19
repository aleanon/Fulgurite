//! Wrapper-table probe, host side: M92/T92.91 (R-g-trait-1).
//! `scripts/wrapper_tables.sh` builds this package's three wrap
//! binaries (none, field and row) and prints what the wrappers add to
//! `.rodata` and `.data.rel.ro` (a seed holds a function pointer, so on a
//! position-independent host its table is relocated data). A record:
//! the gate is the firmware's.
use fulgurite::repeat::Repeat;
use fulgurite::{pass, Constraints, NodeState, StaticTree, Widget};
use fulgurite_widgets::ops::Label;
#[allow(unused_imports)]
use fulgurite_widgets::{Card, ScrollView};

/// A list of plain labels in every variant, so the repeater's own code
/// is in the control too.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 2.0)]
struct Tree {
    title: Label,
    list: Repeat<Label, ()>,
    /// A wrapper as a row template: the arena reads its own tables.
    a: Repeat<Card<Label>, ()>,
    b: Repeat<ScrollView<Label>, ()>,
}

fn main() {
    let mut t = Tree::default();
    let mut st = vec![NodeState::default(); Tree::NODE_COUNT];
    let sty = pass::default_styles(&t);
    let c = Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 600.0 };
    pass::layout(&mut t, &sty, &mut st, c);
    let mut out = fulgurite::DisplayList::new();
    pass::paint(&t, &st, &mut out);
    println!("cmds={} nodes={}", out.len(), Tree::NODE_COUNT);
}
