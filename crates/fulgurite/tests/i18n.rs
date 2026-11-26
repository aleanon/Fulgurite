//! T15.9: translation and mirroring, both allocator-free.

use fulgurite::i18n::{mirror_align, mirror_edges, mirror_styles};
use fulgurite::style::{Align, Edges, TextAlign, TextFlow};
use fulgurite::{Catalogue, Direction, Style};

/// A catalogue as it lives on an embedded target: `const` data in
/// flash, sorted, costing no RAM at all.
static NB: Catalogue = Catalogue {
    lang: "nb",
    direction: Direction::LeftToRight,
    entries: &[("cancel", "Avbryt"), ("ok", "OK"), ("save", "Lagre")],
};

static AR: Catalogue = Catalogue {
    lang: "ar",
    direction: Direction::RightToLeft,
    entries: &[("ok", "حسنا")],
};

#[test]
fn a_catalogue_translates() {
    assert_eq!(NB.tr("save"), "Lagre");
    assert_eq!(NB.tr("cancel"), "Avbryt");
}

/// **A missing translation returns the key.**
#[test]
fn a_missing_key_comes_back_as_itself() {
    // Legible: a half-translated application shows English among
    // translated strings. Blank would not be, and a visible key is a
    // bug report a user can read.
    assert_eq!(NB.tr("delete"), "delete");
    assert_eq!(Catalogue::EMPTY.tr("anything"), "anything");
}

#[test]
fn the_default_catalogue_is_the_identity() {
    // So `tr` is safe to call before anyone has written a translation,
    // and the keys are the English text.
    let c = Catalogue::default();
    assert_eq!(c.tr("Save"), "Save");
    assert!(!c.is_rtl());
}

#[test]
fn the_tables_are_sorted_so_the_binary_search_is_valid() {
    assert!(NB.check(), "nb catalogue is sorted");
    assert!(AR.check());
    assert!(Catalogue::EMPTY.check());
}

#[test]
fn mirroring_swaps_logical_alignment_and_leaves_symmetric_ones() {
    // Start and End are logical, which is the whole reason the layout
    // model has them rather than left and right: mirroring is a swap,
    // not a rewrite.
    assert_eq!(mirror_align(Align::Start, Direction::RightToLeft), Align::End);
    assert_eq!(mirror_align(Align::End, Direction::RightToLeft), Align::Start);
    assert_eq!(mirror_align(Align::Center, Direction::RightToLeft), Align::Center);
    assert_eq!(mirror_align(Align::Fill, Direction::RightToLeft), Align::Fill);
    // And left-to-right changes nothing at all.
    for a in [Align::Start, Align::End, Align::Center, Align::Fill] {
        assert_eq!(mirror_align(a, Direction::LeftToRight), a);
    }
}

#[test]
fn mirroring_swaps_horizontal_padding_only() {
    let e = Edges { left: 1.0, right: 2.0, top: 3.0, bottom: 4.0 };
    let m = mirror_edges(e, Direction::RightToLeft);
    assert_eq!((m.left, m.right), (2.0, 1.0));
    assert_eq!((m.top, m.bottom), (3.0, 4.0), "vertical is unaffected");
    assert_eq!(mirror_edges(e, Direction::LeftToRight), e);
}

/// Three seeds whose `align` is horizontal, as a column's and a leaf's are.
const SEEDS2: [fulgurite::style::Seed; 3] = [fulgurite::style::Seed::WIDGET; 3];

#[test]
fn mirroring_a_style_array_is_a_post_cascade_pass() {
    // Once after the cascade, not per frame -- a locale changes about
    // as often as a stylesheet does.
    let mut styles = vec![
        Style { align: Align::Start, padding: Edges { left: 8.0, right: 2.0, top: 0.0, bottom: 0.0 }, ..Style::default() },
        Style { align: Align::Center, text_flow: TextFlow::DEFAULT.with_align(TextAlign::End), ..Style::default() },
        Style { text_flow: TextFlow::DEFAULT.with_align(TextAlign::Center), ..Style::default() },
    ];
    mirror_styles(&SEEDS2, &mut styles, Direction::RightToLeft);
    assert_eq!(styles[0].align, Align::End);
    assert_eq!((styles[0].padding.left, styles[0].padding.right), (2.0, 8.0));
    assert_eq!(styles[1].align, Align::Center, "symmetric alignment is untouched");
    // M63/T63.3: a text's lines mirror as the box's `align` does.
    // *Injection:* `mirror_styles` without its `text_align` line: "Start
    // text did not become End".
    assert_eq!(styles[0].text_flow.align(), TextAlign::End, "Start text did not become End");
    assert_eq!(styles[1].text_flow.align(), TextAlign::Start, "End text did not become Start");
    assert_eq!(styles[2].text_flow.align(), TextAlign::Center, "centred text is symmetric and untouched");

    // And it is a no-op left-to-right, so a host may call it always.
    let before = styles.clone();
    mirror_styles(&SEEDS2, &mut styles, Direction::LeftToRight);
    assert_eq!(styles, before);
}

#[test]
fn a_catalogue_costs_no_ram() {
    // The whole point of the `const` shape: on an embedded target this
    // lives in flash, exactly as `BakedFace` does.
    fn assert_copy<T: Copy>() {}
    assert_copy::<Catalogue>();
    assert_copy::<Direction>();
}

// ---- the cross axis: M91, R-l-5 ---------------------------------------

use fulgurite::{pass, Constraints, LayoutCx, NodeState, StaticTree, Widget};
use fulgurite_widgets::ops::Fixed;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Toolbar {
    icon: Fixed,
    label: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Stackish {
    narrow: Fixed,
    wide: Fixed,
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 200.0 };

/// Lay `ui` out after the cascade, mirrored right to left.
fn mirrored<W: Widget + fulgurite::widget::Node>(ui: &mut W) -> Vec<NodeState> {
    let mut styles = pass::default_styles(ui);
    mirror_styles(W::SEEDS, &mut styles, Direction::RightToLeft);
    let mut st = vec![NodeState::default(); W::NODE_COUNT];
    let mut m = fulgurite::BlockMetrics;
    let mut cx = LayoutCx::new(&mut m);
    pass::layout_with(ui, &mut cx, &styles, &mut st, VIEW);
    st
}

/// **A row's alignment is vertical, and RTL does not flip it** (M91,
/// R-l-5). `Style::align` is cross-axis alignment, and a row's cross axis
/// is vertical: `mirror_styles` swapped Start and End on every style, so
/// a top-aligned toolbar came out bottom-aligned in Arabic. The test
/// above mirrors a bare `Style` array, which has no axis to get wrong.
#[test]
fn mirroring_leaves_a_rows_vertical_alignment_alone() {
    let mut ui = Toolbar { icon: Fixed { w: 16.0, h: 10.0 }, label: Fixed { w: 40.0, h: 40.0 } };
    let st = mirrored(&mut ui);
    // The setup: the row is as tall as its tallest child, so a 10 px
    // child has 30 px to move in.
    assert_eq!(st[0].size.h, 40.0, "setup: the row is not 40 px tall");
    println!("RTL row: the 10 px child at y {} (want 0, top-aligned as in LTR)", st[1].pos.y);
    assert_eq!(st[1].pos.y, 0.0, "a right-to-left locale moved a row's child down");
}

/// And a column's alignment is horizontal, so RTL does flip it: the
/// mirroring that is right still happens.
#[test]
fn mirroring_still_flips_a_columns_horizontal_alignment() {
    let mut ui = Stackish { narrow: Fixed { w: 10.0, h: 10.0 }, wide: Fixed { w: 40.0, h: 10.0 } };
    let st = mirrored(&mut ui);
    let w = st[0].size.w;
    assert!(w > 10.0, "setup: the column leaves its 10 px child no room to move ({w} px)");
    println!("RTL column {w} px wide: the 10 px child at x {} (want {}, end-aligned)", st[1].pos.x, w - 10.0);
    assert_eq!(st[1].pos.x, w - 10.0, "a right-to-left locale did not mirror a column's child");
}

// ---- what mirroring is not: M92/T92.33 (R-g-critic-3, D13) -------------

/// **Mirroring does not reverse a row** — the limit, held as it stands.
///
/// Right to left changes a row's main-axis order: the first child goes
/// to the right. `mirror_styles` rewrites `align` and padding and
/// nothing else, so child 0 stays left of child 1. D13 withdrew the
/// claim that this module is a right-to-left *layout* and queued the
/// wiring (a direction on the host, applied inside the cascade, and a
/// row placed from its trailing edge) as its own milestone; until then
/// this is what a caller gets, and the rustdoc says so.
///
/// The review's showing asserted the opposite, child 0's x greater than
/// child 1's, and is red on this code: "child 0 at x 0, child 1 at x
/// 16". When the milestone reverses the row, this test goes red and is
/// rewritten with it.
#[test]
fn mirroring_does_not_reverse_a_rows_order() {
    let mut ui = Toolbar { icon: Fixed { w: 16.0, h: 10.0 }, label: Fixed { w: 40.0, h: 40.0 } };
    let st = mirrored(&mut ui);
    println!("RTL row: child 0 at x {}, child 1 at x {} (a reversed row would have 0 right of 1)", st[1].pos.x, st[2].pos.x);
    assert!(st[2].pos.x > 0.0, "setup: the second child is not beside the first");
    assert!(
        st[1].pos.x < st[2].pos.x,
        "child 0 at x {}, child 1 at x {}: mirroring reversed a row, so the limit the rustdoc and the book state is gone",
        st[1].pos.x,
        st[2].pos.x
    );
}
