//! M27/T27.10 — `Pagination`, `Tree`, `DataGrid`.
//!
//! Three widgets that answer *where the data lives* three different
//! ways, because their data differs: a pagination has none, a tree owns
//! its shape (collapsing is arithmetic over the array), and a grid owns
//! nothing — its rows are a `Repeat` the application binds.

// on_event only: these test each widget's arithmetic (the page strip, the
// tree's folding, the grid's columns). Delivery is crates/fulgurite-
// shell/tests/tree_b50.rs and data_grid_b51.rs through a Host, and
// scripts/drive/widgets/data.py live. (M57/D2)

use fulgurite::event::{Event, EventCtx, Key};
use fulgurite_widgets::ops::Label;
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, NodeState, Point, StaticTree};
use fulgurite_widgets::{PageSlot, Branch, Pagination};

// The capacities are the application's (M92/T92.92), so a test names its
// own: a tree of up to fourteen rows, a grid of up to three columns.
type Tree = fulgurite_widgets::Tree<14>;
type DataGrid<R, D> = fulgurite_widgets::DataGrid<R, D, 3>;

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 400.0 };

fn lay<W: Widget + Node>(w: &mut W) -> Vec<NodeState> {
    let styles = fulgurite::pass::default_styles(w);
    let mut st = vec![NodeState::default(); <W as Widget>::NODE_COUNT];
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(w, &mut cx, VIEW, &styles, &mut st, 0);
    }
    Node::place(w, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    st
}

fn press_at<W: Widget + Node>(w: &mut W, local: Point) -> bool {
    let ev = Event::PointerDown {
        x: 0.0,
        y: 0.0,
        button: fulgurite::PointerButton::Left,
        clicks: 1,
    };
    let mut cx = EventCtx::for_event(0, ev);
    cx.local = local;
    w.on_event(&ev, &cx)
}

fn key<W: Node>(w: &mut W, k: Key) -> bool {
    let ev = Event::Key { key: k, down: true };
    w.on_event(&ev, &EventCtx::for_event(0, ev))
}

// ---- Pagination ------------------------------------------------------

/// **First and last always, a gap only where it hides more than one**
/// — M57/B49. The strip was a centred window of nine numbers, re-centred
/// on every change, so a press moved the numbers under the pointer.
fn strip(p: &Pagination) -> Vec<String> {
    (0..p.count())
        .map(|k| match p.slot(k) {
            PageSlot::Page(n) => (n + 1).to_string(),
            PageSlot::Gap => "…".into(),
        })
        .collect()
}

#[test]
fn the_first_and_last_are_always_shown() {
    let mut p = Pagination::new(30);
    println!("page 1:  {:?}", strip(&p));
    assert_eq!(strip(&p), ["1", "2", "3", "4", "5", "6", "7", "…", "30"]);
    p.go(14);
    println!("page 15: {:?}", strip(&p));
    assert_eq!(strip(&p), ["1", "…", "13", "14", "15", "16", "17", "…", "30"]);
    p.go(29);
    println!("page 30: {:?}", strip(&p));
    assert_eq!(strip(&p), ["1", "…", "24", "25", "26", "27", "28", "29", "30"]);
}

/// The keyboard slides the middle only at its edge: a step inside it
/// leaves the numbers where they are.
#[test]
fn the_keyboard_slides_only_at_the_edge() {
    let mut p = Pagination::new(30);
    p.go(14);
    let before = strip(&p);
    p.next_page(); // 16: inside 13..17, not at its edge
    assert_eq!(strip(&p), before, "a step inside the middle moved it");
    p.next_page(); // 17: the edge, so it slides
    println!("after reaching 17: {:?}", strip(&p));
    assert_ne!(strip(&p), before, "reaching the middle's edge did not slide it");
}

/// **A press never moves the numbers**, including a press on the edge of
/// the middle — which is the one the old re-centring moved most.
#[test]
fn a_press_on_a_number_leaves_the_strip_still() {
    let mut p = Pagination::new(30);
    p.go(14);
    let st = lay(&mut p);
    let each = st[0].size.w / 11.0;
    let before = strip(&p);
    // Slot 7 (after the `<`) is the middle's last page, 17.
    press_at(&mut p, Point { x: each * 7.5, y: 10.0 });
    println!("pressed 17: page {}, strip {:?}", p.page() + 1, strip(&p));
    assert_eq!(p.page(), 16, "setup: the press did not go to 17");
    assert_eq!(strip(&p), before, "the numbers moved under the pointer");
}

#[test]
fn a_short_list_shows_every_page() {
    let p = Pagination::new(3);
    assert_eq!(strip(&p), ["1", "2", "3"], "3 pages should show as 3, not padded or gapped");
}

#[test]
fn the_arrows_step_and_stop() {
    let mut p = Pagination::new(3);
    assert!(!p.prev_page(), "previous moved from the first page");
    assert!(p.next_page() && p.next_page(), "next did not reach the last page");
    assert!(!p.next_page(), "next ran past the last page: {}", p.page());
    assert_eq!(p.page(), 2);
}

fn act<W: Node>(w: &mut W, a: fulgurite::Action) -> bool {
    let ev = Event::Action { node: 0, action: a };
    w.on_event(&ev, &EventCtx::for_event(0, ev))
}

/// **A reader presses the arrows** — M97/T97.7 (R-k-close-11):
/// `Increment` and `Decrement` step a page as › and ‹ do, and are
/// declined at either end. The live pass, both strategies, is
/// `event_matrix.rs`'s reach column.
#[test]
fn a_reader_steps_the_pages_and_is_refused_at_the_ends() {
    use fulgurite::Action::{Decrement, Increment};
    let mut p = Pagination::new(3);
    assert!(!act(&mut p, Decrement), "Decrement on the first page was handled");
    let mut steps = 0;
    while act(&mut p, Increment) {
        steps += 1;
        assert!(steps <= 2, "Increment ran past the last page");
    }
    println!("Increment steps from page 1: {steps} (want 2); page {}", p.page() + 1);
    assert_eq!((steps, p.page()), (2, 2), "Increment did not walk to the last page");
    assert!(act(&mut p, Decrement), "Decrement from the last page was declined");
    assert_eq!(p.page(), 1, "Decrement did not step back one");
}

/// A press on a number goes to that page — and the *first* and *last*
/// slots are the arrows, not pages.
#[test]
fn a_press_picks_the_slot_under_it() {
    let mut p = Pagination::new(30);
    let st = lay(&mut p);
    let w = st[0].size.w;
    let each = w / 11.0; // 9 numbers + two arrows
    // Slot 1 is the first page number.
    press_at(&mut p, Point { x: each * 1.5, y: 10.0 });
    assert_eq!(p.page(), 0, "the first number is page 0, got {}", p.page());
    // Slot 3 is the third.
    press_at(&mut p, Point { x: each * 3.5, y: 10.0 });
    assert_eq!(p.page(), 2, "the third number is page 2, got {}", p.page());
    // The last slot is the next arrow.
    press_at(&mut p, Point { x: w - each / 2.0, y: 10.0 });
    assert_eq!(p.page(), 3, "the last slot should be `next`, got page {}", p.page());
    // **And the first slot is the previous arrow, not a page.** Pressed
    // from page 3 it must step back to 2 — a slot that was a *page*
    // would jump to the window's first, which is 0 here and is the
    // difference this catches.
    press_at(&mut p, Point { x: each / 2.0, y: 10.0 });
    assert_eq!(
        p.page(), 2,
        "the first slot should be `previous` (3 -> 2), got page {}",
        p.page()
    );
}

#[test]
fn the_keyboard_steps_and_jumps() {
    let mut p = Pagination::new(10);
    key(&mut p, Key::End);
    assert_eq!(p.page(), 9);
    key(&mut p, Key::Home);
    assert_eq!(p.page(), 0);
    key(&mut p, Key::Right);
    assert_eq!(p.page(), 1);
}

// ---- Tree ------------------------------------------------------------

fn sample() -> Tree {
    Tree::new([
        Branch::new("src", 0),
        Branch::new("lib.rs", 1),
        Branch::new("widgets", 1),
        Branch::new("chart.rs", 2),
        Branch::new("trim.rs", 2),
        Branch::new("README", 0),
    ])
}

#[test]
fn every_row_is_visible_while_everything_is_expanded() {
    let t = sample();
    assert_eq!(t.visible(), 6, "{} of 6 rows visible with all expanded", t.visible());
}

/// **Collapsing hides the whole subtree, not one row.**
#[test]
fn collapsing_hides_everything_under_it() {
    let mut t = sample();
    assert!(t.toggle(2), "`widgets` has children and should toggle");
    assert_eq!(t.visible(), 4, "collapsing `widgets` should hide its two children");
    assert!(!t.is_visible(3) && !t.is_visible(4), "a child stayed visible");
    assert!(t.is_visible(5), "`README` is a sibling and must stay");
}

/// And collapsing a root hides a nested subtree too — two levels, which
/// a walk that checked only the immediate parent would miss.
#[test]
fn collapsing_a_root_hides_its_grandchildren() {
    let mut t = sample();
    t.toggle(0);
    assert_eq!(t.visible(), 2, "only `src` and `README` should remain");
    assert!(!t.is_visible(3), "a grandchild stayed visible under a collapsed root");
}

/// **A leaf cannot be toggled**, which is the difference between a
/// chevron that does nothing and one that is not drawn.
#[test]
fn a_leaf_does_not_toggle() {
    let mut t = sample();
    assert!(!t.has_children(1), "`lib.rs` is a leaf");
    assert!(!t.toggle(1), "a leaf reported a toggle");
    assert_eq!(t.visible(), 6, "toggling a leaf changed what is visible");
}

/// A press lands on the row you can *see*, which is the arithmetic a
/// collapse is most likely to break.
/// **A press lands on the visible row, and this fixture can tell.**
///
/// The first version could not: after collapsing, the k-th visible row
/// and the k-th raw row were both leaves, so a press did nothing either
/// way and an injection reading the raw index left it green. Here the
/// two differ in *kind* — one is a parent, the other a leaf — so only
/// the right reading toggles anything.
///
/// A second test, a_press_hits_the_visible_row_not_the_raw_index, stood beside this
/// one until M27/T27.11's review and is gone: it pressed the *second*
/// visible row, which is the second raw row whether or not anything
/// below it was collapsed, so the raw-index injection left it green
/// too. Its other half — a press on a leaf changes nothing — is
/// `a_leaf_does_not_toggle` and the live drive's own leaf action. Two
/// tests, one of which cannot fail, is one test and a false sense of
/// two.
#[test]
fn a_press_after_a_collapse_reads_the_visible_row_not_the_raw_one() {
    let mut t = Tree::new([
        Branch::new("src", 0),      // 0, parent
        Branch::new("lib.rs", 1),   // 1, leaf
        Branch::new("widgets", 1),  // 2, parent
        Branch::new("chart.rs", 2), // 3, leaf
        Branch::new("docs", 0),     // 4, parent
        Branch::new("book.md", 1),  // 5, leaf
    ]);
    t.toggle(0); // collapse `src`; visible is now [0, 4, 5]
    lay(&mut t);
    assert_eq!(
        t.visible(), 3,
        "setup: collapsing `src` should leave `src`, `docs` and `book.md`"
    );
    // The *second visible* row is `docs` (raw 4, a parent). The second
    // *raw* row is `lib.rs` (a leaf, and hidden).
    press_at(&mut t, Point { x: 40.0, y: 8.0 + 26.0 + 13.0 });
    assert!(
        !t.is_open(4),
        "pressing the second visible row did not collapse `docs` — it read the \
         raw index and hit a hidden leaf"
    );
    assert_eq!(t.visible(), 2, "collapsing `docs` should hide `book.md`");
}

/// **A tree holds what its type says, and counts what it could not** —
/// M92/T92.92 (R-g-api-4, R-g-widgets-4). The capacity was a module
/// constant of thirty-two: a tree of forty branches counted 32 and said
/// nothing. It is the type's `N` now, so forty fit in a `Tree<40>`;
/// given to a `Tree<32>`, the last eight are counted.
#[test]
fn a_tree_holds_its_capacity_and_counts_the_rest() {
    let many = || (0..40).map(|_| Branch::new("x", 0));
    let t = fulgurite_widgets::Tree::<40>::new(many());
    println!("Tree<40> given 40: count {} (expected 40), dropped {} (expected 0)", t.count(), t.dropped());
    assert_eq!((t.count(), t.dropped()), (40, 0), "a tree of 40 branches holds {}", t.count());
    let t = fulgurite_widgets::Tree::<32>::new(many());
    println!("Tree<32> given 40: count {} (expected 32), dropped {} (expected 8)", t.count(), t.dropped());
    assert_eq!(t.count(), 32, "the first thirty-two are kept");
    assert_eq!(t.dropped(), 8, "the eight that did not fit were not counted");
}

/// **Rows that are data** — M92/T92.92: with `String` labels a tree
/// lists what was read at run time, and `set_rows` replaces it.
#[test]
fn a_tree_takes_rows_at_run_time() {
    let read: Vec<(String, u8)> = vec![("src".into(), 0), ("lib.rs".into(), 1)];
    let mut t = fulgurite_widgets::Tree::<8, String>::new(read.iter().map(|(n, d)| Branch::new(n.clone(), *d)));
    drop(read);
    assert_eq!((t.count(), t.label(1), t.has_children(0)), (2, "lib.rs", true));
    t.toggle(0);
    t.selected = Some(1);
    t.set_rows([Branch::new(String::from("docs"), 0)]);
    assert_eq!((t.count(), t.label(0), t.label(1)), (1, "docs", ""), "the old rows are gone");
    assert!(t.is_open(0) && t.selected.is_none(), "new rows start expanded and unselected");
}

// ---- DataGrid --------------------------------------------------------

#[derive(StaticTree, Default)]
#[widget(row, spacing = 8.0)]
struct Row {
    #[widget_id("cell")]
    cell: Label<String>,
}

fn bind(r: &mut Row, i: usize, _: &()) {
    r.cell.set(format!("row {i}"));
}

#[test]
fn a_grid_is_two_table_nodes_whatever_its_rows() {
    assert_eq!(
        <DataGrid<Row, ()> as Widget>::NODE_COUNT,
        2,
        "a grid over a virtualized `Repeat` is its own node and the repeater's"
    );
}

#[test]
fn the_rows_get_what_is_left_under_the_header() {
    let mut g = DataGrid::<Row, ()>::new(["Name", "Size"], 40, 24.0, bind);
    let st = lay(&mut g);
    let (grid, rows) = (st[0].size.h, st[1].size.h);
    assert!(grid > 0.0, "setup: the grid has no height");
    assert!(
        (grid - rows - 28.0).abs() < 0.01,
        "the rows are {rows} in a {grid} grid — the header takes 28"
    );
    assert!(
        st[1].pos.y - st[0].pos.y >= 28.0,
        "the rows start at {} and overlap the header",
        st[1].pos.y - st[0].pos.y
    );
}

/// **The grid owns no data.** Its rows come from the `Repeat`'s bind,
/// which is the application's — and the count is the application's too.
#[test]
fn the_grid_reports_its_columns_and_the_repeater_its_rows() {
    let g = DataGrid::<Row, ()>::new(["Name", "Size", "Modified"], 40, 24.0, bind);
    assert_eq!(g.columns(), 3);
    assert_eq!(g.column(1), "Size");
    assert_eq!(g.rows.count, 40, "the row count belongs to the repeater");
}

/// A long grid can be scrolled, which is M27/T27.4's fix reaching
/// through a wrapper: the rows must be given the grid's **resolved**
/// height, not the limits the grid was offered.
#[test]
fn a_grid_taller_than_its_box_can_scroll() {
    let mut g = DataGrid::<Row, ()>::new(["Name"], 60, 24.0, bind);
    let st = lay(&mut g);
    let (grid, viewport) = (st[0].size.h, st[1].size.h);
    // **The viewport, against the grid — not the content against the
    // viewport.** This asserted `max_scroll > 0`, which its own doc
    // called "the rows get the grid's resolved height, not the limits it
    // was offered": 60 rows of 24 px is 1440, over both the grid (200)
    // and the offered limit (400), so the sign could not change and the
    // injection the doc named left it green (M27/T27.11, finding 9).
    assert!(
        (viewport - (grid - 28.0)).abs() < 0.5,
        "the rows resolved to {viewport} px inside a {grid} px grid with a \
         28 px header — they were measured against the limits they were \
         offered ({}), not against the box the grid resolved to",
        VIEW.max_h
    );
    assert!(
        g.rows.max_scroll(viewport) > 0.0,
        "60 rows of 24 in a {viewport} px body reported nothing to scroll"
    );
}

/// **The wheel has to *reach* the rows.**
///
/// `a_grid_taller_than_its_box_can_scroll` asserts a number the grid
/// computes; this walks the path a wheel actually takes — hit test,
/// then `on_event` on the node the hit names — because "the repeater
/// could scroll" and "a wheel over the grid scrolls it" are different
/// claims, and `just widget-drive` found the second one false while the
/// first was green (M27/T27.10).
#[test]
fn a_wheel_over_the_body_scrolls_it() {
    let mut g = DataGrid::<Row, ()>::new(["Name"], 60, 24.0, bind);
    let st = lay(&mut g);
    let (x, y) = (200.0, st[1].pos.y + st[1].size.h / 2.0);
    let h = Node::hit(&g, &st, 0, x, y).expect("a wheel over the body hit nothing");
    assert_eq!(h.node, 1, "the body's hit named node {}, not the rows", h.node);
    let before = g.rows.first_row();
    let ev = Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy: -120.0 };
    let took = g.node_mut(h.node as usize).on_event(&ev, &EventCtx::for_event(h.node, ev));
    assert!(
        took,
        "the rows declined a wheel with {} px of scroll available",
        g.rows.max_scroll(st[1].size.h)
    );
    let st = lay(&mut g);
    assert!(
        g.rows.first_row() > before,
        "first visible row {} -> {} after a 120 px wheel over a {} px body",
        before,
        g.rows.first_row(),
        st[1].size.h
    );
}

// ---- what the T27.11 review found ------------------------------------

/// **A tree taller than its pane stays inside it** (M27/T27.11, finding 2).
///
/// The showcase seeds seven rows into a 200 px pane and they come to
/// 198 — so the over-full case, which is every real file tree, was
/// unreachable from the one fixture anybody looked at. With five more
/// rows the review measured 116 px of rows painted over the note below
/// the widget.
///
/// Asserted on the *commands*, not on a pixel: `Recording` keeps the
/// clip stack, so "nothing was drawn outside the box" is a question the
/// display list can answer exactly.
#[test]
fn a_tree_taller_than_its_pane_is_clipped_to_it() {
    use fulgurite::display::{Cmd, DisplayList};

    let mut t = Tree::new(LONG.iter().take(14).map(|l| Branch { label: *l, depth: 0 }));
    assert_eq!((t.count(), t.dropped()), (14, 0), "setup: the fourteen rows are not all held");
    let styles = fulgurite::pass::default_styles(&t);
    let mut st = vec![NodeState::default(); <Tree as Widget>::NODE_COUNT];
    // A pane four rows tall, which is what a sidebar is.
    let pane = Constraints { min_w: 0.0, max_w: 260.0, min_h: 0.0, max_h: 104.0 };
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(&mut t, &mut cx, pane, &styles, &mut st, 0);
    }
    Node::place(&mut t, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    let box_h = st[0].size.h;
    assert_eq!(box_h, 104.0, "setup: the pane did not clamp the tree");
    assert!(
        t.visible() as f32 * 26.0 > box_h,
        "setup: {} rows of 26 px do not overflow a {box_h} px pane — the \
         fixture cannot exhibit what this test is about",
        t.visible()
    );

    let mut list = DisplayList::new();
    Node::paint(&t, &st, 0, &mut list);
    // **The clip stack, walked.** `push_clip` records a command; it does
    // not trim the rects that follow — so "is it clipped" is a question
    // about what is *in force* when a run is recorded, and a test that
    // only looked at rects would pass with or without the clip.
    let mut stack: Vec<[f32; 4]> = Vec::new();
    let (mut below, mut escaped, mut lowest) = (0, 0, 0.0f32);
    for c in &list.cmds {
        match c {
            Cmd::PushClip { rect } => stack.push(*rect),
            Cmd::PopClip => {
                stack.pop();
            }
            Cmd::Text { rect, .. } => {
                if rect[1] < box_h {
                    continue;
                }
                below += 1;
                lowest = lowest.max(rect[1]);
                // Clipped away only if something in force ends above it.
                if !stack.iter().any(|c| c[3] <= rect[1]) {
                    escaped += 1;
                }
            }
            _ => {}
        }
    }
    assert!(below > 0, "setup: no row was drawn below the pane at all");
    assert_eq!(
        escaped, 0,
        "{escaped} of {below} text runs below the tree's own {box_h} px box \
         (the lowest at y {lowest}) are painted with no clip that excludes them"
    );
}

/// Fourteen labels, long enough to be visible if they escape.
const LONG: [&str; 14] = [
    "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india", "juliett",
    "kilo", "lima", "mike", "november",
];

/// **The current page's number is inside its own pill** (M27/T27.11,
/// finding 1).
///
/// The pill was centred in the slot and the digit left-aligned in it, so
/// the glyph sat 3 px outside the pill — and, being painted in the
/// pill's contrast colour, on the control's own background. The review
/// counted **zero** non-background pixels inside the pill: the selected
/// page read as an empty lozenge.
///
/// Asserted on the commands, where "inside" is exact.
#[test]
fn the_current_page_number_is_inside_its_pill() {
    use fulgurite::display::{Cmd, DisplayList};

    let mut p = Pagination::new(30);
    assert!(p.go(4), "setup: the pagination did not move off page 0");
    let styles = fulgurite::pass::default_styles(&p);
    let mut st = vec![NodeState::default(); <Pagination as Widget>::NODE_COUNT];
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(&mut p, &mut cx, VIEW, &styles, &mut st, 0);
    }
    Node::place(&mut p, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);

    let mut list = DisplayList::new();
    Node::paint(&p, &st, 0, &mut list);
    // The pill is the only rounded rect in the control's foreground
    // colour; "5" is the run whose text is "5".
    let fg = styles[0].color;
    let pill = list
        .cmds
        .iter()
        .find_map(|c| match c {
            Cmd::RoundedRect { rect, color, .. } if *color == fg => Some(*rect),
            _ => None,
        })
        .expect("no selection pill was painted");
    let digit = list
        .cmds
        .iter()
        .find_map(|c| match c {
            Cmd::Text { rect, text, .. } if list.str_of(*text) == "5" => Some(*rect),
            _ => None,
        })
        .expect("the current page's number was not painted at all");
    println!("pill x {:.1}..{:.1}, digit x {:.1}..{:.1}", pill[0], pill[2], digit[0], digit[2]);
    assert!(
        digit[0] >= pill[0] && digit[2] <= pill[2],
        "the digit's x {:.1}..{:.1} is not inside the pill's {:.1}..{:.1}; it is \
         painted in the pill's contrast colour, so anything outside is invisible",
        digit[0],
        digit[2],
        pill[0],
        pill[2]
    );
    // And centred, not merely inside: a digit shoved against one edge
    // would satisfy the bound above and still look wrong.
    let slack = ((digit[0] - pill[0]) - (pill[2] - digit[2])).abs();
    assert!(
        slack < 1.0,
        "the digit sits {:.1} px off the pill's centre",
        slack
    );
}

/// A page number past the old table's end is still its own number.
#[test]
fn a_page_number_is_not_clamped_to_a_table() {
    for (n, want) in [(1usize, "1"), (9, "9"), (33, "33"), (34, "34"), (1234, "1234")] {
        assert_eq!(
            fulgurite_widgets::PageLabel::new(n).as_str(),
            want,
            "page {n} rendered wrong"
        );
    }
}

/// **Every digit a page count can have** — R-h-widgets-8. The label kept
/// five digits and its loop stopped when the buffer filled, dropping the
/// high digits: page 123,456 was drawn "23456", on the current page's
/// pill too, while `observe` (which formats separately) said 123456.
/// `Pagination::new` takes any `usize`.
#[test]
fn a_page_number_keeps_all_its_digits() {
    let max = usize::MAX.to_string();
    let mut wrong = Vec::new();
    for n in [99_999usize, 100_000, 123_456, 4_294_967_295, usize::MAX] {
        let got = fulgurite_widgets::PageLabel::new(n).as_str().to_string();
        let want = if n == usize::MAX { max.clone() } else { n.to_string() };
        println!("PageLabel({n}) = {got:?}");
        if got != want {
            wrong.push((n, got));
        }
    }
    // What a paginator paints: the last page of 200,000, current.
    let mut p = fulgurite_widgets::Pagination::new(200_000);
    p.go(199_999);
    let st = lay(&mut p);
    let mut l = fulgurite::display::DisplayList::new();
    Node::paint(&p, &st, 0, &mut l);
    let texts: Vec<String> = l
        .cmds
        .iter()
        .filter_map(|c| match c {
            fulgurite::display::Cmd::Text { text, .. } => Some(l.str_of(*text).to_string()),
            _ => None,
        })
        .collect();
    println!("200,000 pages on the last: painted {texts:?}");
    assert!(wrong.is_empty(), "page numbers lost digits: {wrong:?}");
    assert!(texts.iter().any(|t| t == "200000"), "the last page is not painted as 200000: {texts:?}");
}

/// A row built the way `DataGrid` documents: two cells that each take
/// their column — a derived container is `FILL` across its main axis, so
/// the row divides evenly for itself — and pad their own text off the
/// column's rule by `CELL_INSET`, since the grid draws its rules on the
/// column boundaries and cannot inset a label inside a row it does not own.
#[derive(StaticTree)]
#[widget(row, spacing = 0.0)]
struct Cell {
    lead: fulgurite_widgets::ops::Fixed,
    #[widget_id("cell-label")]
    l: Label<String>,
}

impl Default for Cell {
    fn default() -> Self {
        Cell { lead: fulgurite_widgets::ops::Fixed { w: DataGrid::<Wide, ()>::CELL_INSET, h: 0.0 }, l: Label::default() }
    }
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Wide {
    #[widget_id("wide-name")]
    name: Cell,
    #[widget_id("wide-size")]
    size: Cell,
}

fn bind_wide(r: &mut Wide, i: usize, _: &()) {
    r.name.l.set(format!("file-{i:03}.rs"));
    r.size.l.set(format!("{} KB", i + 1));
}

/// **The header sits over the rows, not beside them** (M27/T27.11,
/// finding 4).
///
/// The grid draws its header at `k * column_width + CELL_INSET`; a row
/// that follows the same rule lines up, and this is the assertion that
/// says so — column by column, on the painted text, not on the
/// arithmetic that produced it.
#[test]
fn the_header_sits_over_a_row_that_follows_the_column_rule() {
    use fulgurite::display::{Cmd, DisplayList};

    let mut g = DataGrid::<Wide, ()>::new(["Name", "Size"], 40, 24.0, bind_wide);
    let styles = fulgurite::pass::default_styles(&g);
    let mut st = vec![NodeState::default(); <DataGrid<Wide, ()> as Widget>::NODE_COUNT];
    let grid = Constraints { min_w: 320.0, max_w: 320.0, min_h: 0.0, max_h: 220.0 };
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(&mut g, &mut cx, grid, &styles, &mut st, 0);
    }
    Node::place(&mut g, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    // After layout, which is when the gutter is known.
    let each = g.column_width(320.0);
    let rows = st[1];
    println!("column {each} px; the rows' box starts at x {} and is {} wide", rows.pos.x, rows.size.w);
    assert!(rows.pos.x > 0.0, "setup: no row-number gutter to the left of the rows");
    assert!((rows.size.w - 2.0 * each).abs() < 0.5, "setup: the rows' box is {} px, not two columns of {each}", rows.size.w);

    let mut list = DisplayList::new();
    Node::paint(&g, &st, 0, &mut list);
    let x_of = |want: &str| {
        list.cmds.iter().find_map(|c| match c {
            Cmd::Text { rect, text, .. } if list.str_of(*text) == want => Some(rect[0]),
            _ => None,
        })
    };
    let pairs = [("Name", "file-000.rs"), ("Size", "1 KB")];
    for (head, cell) in pairs {
        let h = x_of(head).unwrap_or_else(|| panic!("no header {head:?} was painted"));
        let c = x_of(cell).unwrap_or_else(|| panic!("no cell {cell:?} was painted"));
        println!("{head}: header x {h:.1}, cell x {c:.1}");
        assert!(
            (h - c).abs() < 0.5,
            "the {head:?} header is at x {h:.1} and its first value at x {c:.1} — \
             {:.1} px apart, so the column reads beside its heading",
            (h - c).abs()
        );
    }
}

/// **The pointer's row is reachable without pressing anything**
/// (M27/T27.11, finding 3).
///
/// `Tree::on_event` tracked a hot row from `PointerMove` — an event a
/// widget receives only under pointer capture, which is granted only to
/// a node that consumed a `PointerDown`. So the highlight could appear
/// only while the button was still held after a fold, and two
/// screenshots of a hovered tree were byte-identical. The move is now
/// re-asked as `Event::Hover`, and this is the test that says so.
#[test]
fn a_hover_lights_the_row_under_the_pointer() {
    let mut t = sample();
    let st = lay(&mut t);
    let row_y = |k: usize| 8.0 + 26.0 * k as f32 + 13.0;

    // A move is *not* delivered: that is `Slider`'s contract and the
    // reason this is a second event rather than a flag.
    let mv = Event::PointerMove { x: 40.0, y: row_y(2) };
    assert!(
        !Node::on_event(&mut t, &mv, &EventCtx::for_event(0, mv)),
        "a bare PointerMove reached the tree; it must not — see Event::Hover"
    );

    let mut lit = |k: usize| {
        let ev = Event::Hover { x: 40.0, y: row_y(k) };
        let mut cx = EventCtx::for_event(0, ev);
        cx.local = Point { x: 40.0, y: row_y(k) };
        let moved = Node::on_event(&mut t, &ev, &cx);
        (moved, t.hot())
    };
    let (moved, hot) = lit(2);
    assert!(moved, "the first hover reported nothing changed");
    assert_eq!(hot, Some(2), "the hover lit row {hot:?}, not the one under it");
    let (moved, hot) = lit(4);
    assert!(moved, "moving to another row reported nothing changed");
    assert_eq!(hot, Some(4), "the highlight did not follow to row 4");
    // And a second hover on the same row is not a change: a tree that
    // reported one on every move would repaint the window on every
    // pointer sample.
    let (moved, _) = lit(4);
    assert!(!moved, "hovering the same row again reported a change");
    let _ = st;
}

/// A hover tints the slot under the pointer, and leaving clears it
/// (M57/B49). Delivered as the pass delivers it: `Hover` to the hit node.
#[test]
fn a_hovered_page_is_tinted() {
    let mut p = Pagination::new(30);
    let st = lay(&mut p);
    let each = st[0].size.w / 11.0;
    let tints = |p: &Pagination| {
        let mut list = fulgurite::display::DisplayList::new();
        Node::paint(p, &st, 0, &mut list);
        list.cmds.iter().filter(|c| matches!(c, fulgurite::display::Cmd::RoundedRect { color, .. } if color.3 > 0 && color.3 < 0x40)).count()
    };
    let hover = Event::Hover { x: 0.0, y: 0.0 };
    let mut cx = EventCtx::for_event(0, hover);
    cx.local = Point { x: each * 4.5, y: 10.0 };
    let changed = p.on_event(&hover, &cx);
    let lit = tints(&p);
    let left = p.on_event(&Event::Leave, &EventCtx::for_event(0, Event::Leave));
    println!("hover changed {changed}, tints {lit}; leave changed {left}, tints {}", tints(&p));
    assert!(changed && lit == 1, "no tint under the pointer");
    assert!(left && tints(&p) == 0, "the tint outlived the pointer");
}
