//! M94/T94.23 (R-h-embedded-2, D4): `assert_stack_budget!` refuses a
//! 40-deep tree at 8 KB. The derive's own `DEPTH <= MAX_DEPTH` lets it
//! through, which is the claim the book withdrew.
use fulgurite::StaticTree;
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column)]
struct L0 {
    a: Label,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L1 {
    a: Label,
    b: L0,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L2 {
    a: Label,
    b: L1,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L3 {
    a: Label,
    b: L2,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L4 {
    a: Label,
    b: L3,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L5 {
    a: Label,
    b: L4,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L6 {
    a: Label,
    b: L5,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L7 {
    a: Label,
    b: L6,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L8 {
    a: Label,
    b: L7,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L9 {
    a: Label,
    b: L8,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L10 {
    a: Label,
    b: L9,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L11 {
    a: Label,
    b: L10,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L12 {
    a: Label,
    b: L11,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L13 {
    a: Label,
    b: L12,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L14 {
    a: Label,
    b: L13,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L15 {
    a: Label,
    b: L14,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L16 {
    a: Label,
    b: L15,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L17 {
    a: Label,
    b: L16,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L18 {
    a: Label,
    b: L17,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L19 {
    a: Label,
    b: L18,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L20 {
    a: Label,
    b: L19,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L21 {
    a: Label,
    b: L20,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L22 {
    a: Label,
    b: L21,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L23 {
    a: Label,
    b: L22,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L24 {
    a: Label,
    b: L23,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L25 {
    a: Label,
    b: L24,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L26 {
    a: Label,
    b: L25,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L27 {
    a: Label,
    b: L26,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L28 {
    a: Label,
    b: L27,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L29 {
    a: Label,
    b: L28,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L30 {
    a: Label,
    b: L29,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L31 {
    a: Label,
    b: L30,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L32 {
    a: Label,
    b: L31,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L33 {
    a: Label,
    b: L32,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L34 {
    a: Label,
    b: L33,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L35 {
    a: Label,
    b: L34,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L36 {
    a: Label,
    b: L35,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L37 {
    a: Label,
    b: L36,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L38 {
    a: Label,
    b: L37,
}
#[derive(StaticTree, Default)]
#[widget(column)]
struct L39 {
    a: Label,
    b: L38,
}

// The derive accepts it: 41 levels is under `MAX_DEPTH`'s 64.
const _: () = assert!(<L39 as fulgurite::Widget>::DEPTH <= fulgurite::MAX_DEPTH);

fulgurite::assert_stack_budget!(L39, 8 * 1024);

fn main() {}
