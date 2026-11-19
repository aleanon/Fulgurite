//! M92/T92.98: a generic struct derives (`pass_generic.rs`); an enum
//! widget has no generic lowering and says so in one sentence.
use fulgurite::StaticTree;
use fulgurite_widgets::ops::Label;

#[derive(StaticTree)]
enum Pane<W> {
    A(Label),
    B(W),
}

fn main() {}
