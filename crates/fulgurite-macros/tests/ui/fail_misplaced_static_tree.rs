//! M98/T98.22 (R-m-agent-reload-macros-1): a `StaticTree` attribute where
//! the derive does not read it is refused. Each item below misplaces one;
//! before T98.22 the struct's field-level `#[widget(column)]` compiled and
//! laid nothing out as a column. (`#[widget_id]` on the struct is
//! `fail_widget_id_on_struct.rs`'s, and on a variant
//! `fail_enum_widget_attr.rs`'s.)
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(row)]
struct OnAField {
    #[widget(column)]
    a: Label,
}

#[derive(StaticTree)]
enum WidgetOnAVariant {
    #[widget(row)]
    A(Label),
}

#[derive(StaticTree)]
enum WidgetOnAVariantField {
    A(#[widget(row)] Label),
}

#[derive(StaticTree)]
enum IdOnAVariantField {
    A(#[widget_id("a")] Label),
}

#[derive(StaticTree)]
enum ClassOnAVariant {
    #[widget_class("c")]
    A(Label),
}

#[derive(StaticTree)]
enum ClassOnAVariantField {
    A(#[widget_class("c")] Label),
}

fn main() {}
