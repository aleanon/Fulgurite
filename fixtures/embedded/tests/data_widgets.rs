//! **The data widgets on the leaf tier** — M92/T92.44 (R-g-widgets-5).
//!
//! `embedded::DataUi` names a `Tree`, a `Pagination` and a `RangeSlider`
//! from `fulgurite-widgets` with no feature. This package asks the core
//! and the widgets crate for none, so the test is the leaf tier's; and
//! `src/bin/firmware_data.rs` links the same tree for thumbv7em.
//!
//! *Red* before the move: the widgets' modules were behind `alloc`, and
//! the fixture did not compile: "could not find `Tree` in
//! `fulgurite_widgets`", and the same for `Pagination` and `RangeSlider`.

use embedded::{data_fill, data_frame, Checksum, DataUi, DATA_NODES};
use fulgurite::{wid_index, NodeState, Style};

/// Each of the three is laid out with a box and paints.
#[test]
fn the_data_widgets_lay_out_and_paint_without_an_allocator() {
    let mut ui = DataUi::default();
    data_fill(&mut ui);
    let mut st = [NodeState::default(); DATA_NODES];
    let mut sty = [Style::default(); DATA_NODES];
    let mut out = Checksum::default();
    data_frame(&mut ui, &mut st, &mut sty, &mut out);
    for (name, i) in [
        ("tree", wid_index!(DataUi, "tree")),
        ("pages", wid_index!(DataUi, "pages")),
        ("range", wid_index!(DataUi, "range")),
    ] {
        let r = fulgurite::ops::rect_of(&st[i]);
        println!("{name}: {:?}", r);
        assert!(r[2] > r[0] && r[3] > r[1], "{name} was laid out with no box: {r:?}");
    }
    println!("{} commands, {} glyphs", out.cmds, out.glyphs);
    assert!(out.cmds > 10, "the three painted {} commands", out.cmds);
    assert!(out.glyphs > 0, "no label of the tree or the pages was drawn");
}
