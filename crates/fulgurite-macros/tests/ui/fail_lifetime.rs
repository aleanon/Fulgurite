//! M92/T92.98: a generic struct derives (`pass_generic.rs`); a lifetime
//! parameter is refused, because a tree owns its widgets.
use fulgurite::StaticTree;
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Borrowed<'a, T> {
    a: Label,
    t: std::marker::PhantomData<&'a T>,
}

fn main() {}
