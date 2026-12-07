//! M27/T27.9 — `OptionList`, `PickList`, `Combobox`, `Menu`.
//!
//! One type with three presentations, and the difference between them is
//! exactly two things: whether there is a trigger, and whether typing in
//! it filters.

// on_event only: these test the option logic and filtering, one call deep.
// What the pass delivers -- a choice closing the list, Escape, the keyboard
// -- is crates/fulgurite-shell/tests/chooser_closes.rs, and
// scripts/drive/widgets/choose.py drives it live. (M57/D2)

use fulgurite::event::{Event, EventCtx, Key};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, NodeState, Point};
// Four options: `OPTS`' length. The capacity is the application's
// (M92/T92.92), so a test names its own.
type OptionList = fulgurite_widgets::OptionList<4>;
type PickList = fulgurite_widgets::PickList<4>;
type Combobox = fulgurite_widgets::Combobox<4>;
type Menu = fulgurite_widgets::Menu<4>;

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 400.0 };
const OPTS: [&str; 4] = ["Apple", "Banana", "Cherry", "apricot"];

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

fn release_at<W: Widget + Node>(w: &mut W, y: f32) -> bool {
    let ev = Event::PointerUp { x: 0.0, y: 0.0, button: fulgurite::PointerButton::Left };
    let mut cx = EventCtx::for_event(0, ev);
    cx.local = Point { x: 10.0, y };
    w.on_event(&ev, &cx)
}

// ---- OptionList ------------------------------------------------------

/// **A release chooses, a press does not.** Every menu in every toolkit
/// commits on release; choosing on the press also closes the list under
/// a finger that is still down.
#[test]
fn a_release_chooses_and_a_press_does_not() {
    let mut l = OptionList::new(OPTS);
    lay(&mut l);
    let ev = Event::PointerDown {
        x: 0.0,
        y: 0.0,
        button: fulgurite::PointerButton::Left,
        clicks: 1,
    };
    let mut cx = EventCtx::for_event(0, ev);
    cx.local = Point { x: 10.0, y: 40.0 };
    l.on_event(&ev, &cx);
    assert_eq!(l.take_picked(), None, "a press chose a row");
    release_at(&mut l, 40.0);
    assert_eq!(l.take_picked(), Some(1), "a release did not choose the second row");
}

/// Taken once: a choice served twice is two selections from one press.
#[test]
fn a_choice_is_taken_once() {
    let mut l = OptionList::new(OPTS);
    lay(&mut l);
    release_at(&mut l, 10.0);
    assert_eq!(l.take_picked(), Some(0));
    assert_eq!(l.take_picked(), None, "the same choice was served twice");
}

/// **A row is chosen where it is painted, whatever the padding** — M91,
/// R-widgets-other-2. `on_event` took a literal 6 px off the pointer's y
/// for the top padding while `paint` offset the rows by the styled one,
/// so with `padding-top: 12px` a release near a row's foot chose the
/// next. Every test above ran on the default 6 px, where the two agree —
/// M27/T27.11 #14 fixed this same split in `Tree`.
#[test]
fn a_release_chooses_the_row_painted_under_it_with_a_styled_padding() {
    let mut l = OptionList::new(OPTS);
    let mut styles = fulgurite::pass::default_styles(&l);
    styles[0].padding.top = 12.0;
    let mut st = vec![NodeState::default(); 1];
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(&mut l, &mut cx, VIEW, &styles, &mut st, 0);
    }
    Node::place(&mut l, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    assert_eq!(st[0].pad.1, 12.0, "setup: the styled padding did not resolve");
    // Row 0 is painted over [pad, pad + 30): 3 px above its foot.
    let y = st[0].pad.1 + 30.0 - 3.0;
    release_at(&mut l, y);
    let got = l.take_picked();
    println!("padding-top {}: release at y {y}, inside painted row 0; chose {got:?} (want Some(0))", st[0].pad.1);
    assert_eq!(got, Some(0), "a release chose a row other than the one painted under it");
}

/// **A release below the last row chooses nothing** — R-h-widgets-5.
/// `row_at` clamped its index to the last row shown, so a release in a
/// list's bottom padding, or anywhere in the empty part of a box taller
/// than its rows (a `Fixed` height, a filtered combobox showing two
/// matches), chose the last option and closed the chooser. `Tree` and
/// `CommandList` answer `None` there.
#[test]
fn a_release_below_the_last_row_chooses_nothing() {
    let lay_h = |l: &mut OptionList, h: Option<f32>| {
        let mut styles = fulgurite::pass::default_styles(l);
        if let Some(h) = h {
            styles[0].height = fulgurite::Length::Fixed(h);
        }
        let mut st = vec![NodeState::default(); 1];
        let mut m = fulgurite::cx::BlockMetrics;
        {
            let mut cx = fulgurite::LayoutCx::new(&mut m);
            Node::layout(l, &mut cx, VIEW, &styles, &mut st, 0);
        }
        Node::place(l, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
        st[0]
    };
    // A box taller than its four rows.
    let mut l = OptionList::new(OPTS);
    let s = lay_h(&mut l, Some(280.0));
    let took = release_at(&mut l, 260.0);
    let tall = l.take_picked();
    println!("box {}x{}: release at y 260, below four rows: handled={took}, chose {tall:?}", s.size.w, s.size.h);
    // Its own height: the bottom padding, under the last row.
    let mut l = OptionList::new(OPTS);
    let s = lay_h(&mut l, None);
    let y = s.size.h - 2.0;
    let took = release_at(&mut l, y);
    let pad = l.take_picked();
    println!("box {}x{} (pad bottom {}): release at y {y}: handled={took}, chose {pad:?}", s.size.w, s.size.h, s.pad.3);
    assert_eq!(tall, None, "a release below the last row of a tall list chose an option");
    assert_eq!(pad, None, "a release in the bottom padding chose the last option");
    // And the last row itself still chooses (the gate accepts as well).
    let mut l = OptionList::new(OPTS);
    let s = lay_h(&mut l, None);
    release_at(&mut l, s.size.h - s.pad.3 - 3.0);
    assert_eq!(l.take_picked(), Some(3), "a release on the last row did not choose it");
}

/// The filter ignores case and matches anywhere.
#[test]
fn the_filter_ignores_ascii_case_and_matches_anywhere() {
    let mut l = OptionList::new(OPTS);
    l.filter("ap");
    assert_eq!(l.shown(), 2, "`ap` should match Apple and apricot, got {}", l.shown());
    l.filter("RR");
    assert_eq!(l.shown(), 1, "`RR` should match Cherry, got {}", l.shown());
}

/// **One case fold for every search** — M98/T98.36 (R-m-widgets-other-3,
/// Q13). The filter folded ASCII only while type-ahead (`find_prefix`)
/// folded each character, so `"öl"` found nothing in `"Ölberg"` that `'ö'`
/// found by type-ahead. Both fold character by character now, each by its
/// `to_lowercase` sequence. A character whose lowercase is several
/// (`İ`, U+0130, to `i̇`) matches only the same sequence, not the plain
/// `i` (`"izm"` finds nothing, `"İZM"` finds İzmir); and the folded lengths differ from the bytes (`"ß"` is two bytes,
/// `"ẞ"` three), so no length guard may refuse a needle longer in bytes.
/// Each case prints what it matched beside what it wants.
#[test]
fn the_filter_and_type_ahead_share_one_case_fold() {
    fn shown(l: &OptionList) -> Vec<String> {
        (0..l.shown()).filter_map(|k| l.nth_shown(k)).map(|i| l.option(i).to_owned()).collect()
    }
    let mut l = OptionList::new(["Ölberg", "Zürich", "Oslo", "İzmir"]);
    let mut wrong = Vec::new();
    for (needle, want) in [
        ("öl", vec!["Ölberg"]),
        ("ÖL", vec!["Ölberg"]),
        ("ZÜR", vec!["Zürich"]),
        ("zür", vec!["Zürich"]),
        ("o", vec!["Oslo"]),
        ("İZM", vec!["İzmir"]),
        ("izm", vec![]),
    ] {
        l.filter(needle);
        let got = shown(&l);
        println!("  filter {needle:?}: {got:?} (want {want:?})");
        if got != want {
            wrong.push(format!("filter {needle:?}: {got:?}, want {want:?}"));
        }
    }
    let mut ss = OptionList::new(["Straße", "Strasse"]);
    ss.filter("STRAẞE");
    let got = shown(&ss);
    println!("  filter \"STRAẞE\" (longer in bytes than \"Straße\"): {got:?} (want [\"Straße\"])");
    if got != ["Straße"] {
        wrong.push(format!("filter STRAẞE: {got:?}, want [Straße]"));
    }
    l.filter("");
    for (ch, want) in [('ö', Some(0)), ('Ö', Some(0)), ('z', Some(1)), ('İ', Some(3)), ('i', None)] {
        let got = l.find_prefix(ch, None);
        println!("  find_prefix({ch:?}): {got:?} (want {want:?})");
        if got != want {
            wrong.push(format!("find_prefix({ch:?}): {got:?}, want {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "the searches do not share one fold: {wrong:#?}");
}

/// **An empty filter shows everything.** One that hid every row when the
/// field was cleared would make a combobox unusable the moment anyone
/// deleted their query.
#[test]
fn an_empty_filter_shows_everything() {
    let mut l = OptionList::new(OPTS);
    l.filter("zzz");
    assert_eq!(l.shown(), 0, "setup: nothing should match `zzz`");
    l.filter("");
    assert_eq!(l.shown(), OPTS.len(), "clearing the filter hid {} rows", OPTS.len() - l.shown());
    l.filter("   ");
    assert_eq!(l.shown(), OPTS.len(), "whitespace is not a query either");
}

/// **A filtered list chooses the row you can see**, not the one at that
/// index in the unfiltered set. This is the arithmetic a filter is most
/// likely to get wrong.
#[test]
fn a_filtered_list_chooses_by_visible_position() {
    let mut l = OptionList::new(OPTS);
    l.filter("ap");
    lay(&mut l);
    // The second *visible* row is `apricot`, which is index 3.
    release_at(&mut l, 40.0);
    assert_eq!(
        l.take_picked(), Some(3),
        "the second visible row of a filtered list is `apricot` (index 3)"
    );
}

/// **A list holds what its type says, and counts what it could not** —
/// M92/T92.92 (R-g-api-4, R-g-widgets-4). The capacity was a module
/// constant of sixteen: a pick list of twenty options counted 16 and
/// said nothing. It is the type's `N` now, so twenty fit in a
/// `PickList<20>`; given to a `PickList<16>`, the last four are counted.
#[test]
fn a_pick_list_holds_its_capacity_and_counts_the_rest() {
    let many = ["x"; 20];
    let p = fulgurite_widgets::PickList::<20>::new(many);
    let (count, dropped) = (p.list.content.count(), p.dropped());
    println!("PickList<20> given 20: count {count} (expected 20), dropped {dropped} (expected 0)");
    assert_eq!((count, dropped), (20, 0), "a pick list of 20 options holds {count}");
    let p = fulgurite_widgets::PickList::<16>::new(many);
    let (count, dropped) = (p.list.content.count(), p.dropped());
    println!("PickList<16> given 20: count {count} (expected 16), dropped {dropped} (expected 4)");
    assert_eq!(count, 16, "the first sixteen are kept");
    assert_eq!(dropped, 4, "the four that did not fit were not counted");
}

/// **Options that are data** — M92/T92.92. `&'static str` was the only
/// storage, so options read at run time needed a leak; with `String` a
/// combobox owns them, and `set_options` replaces them: the selection is
/// kept by position, moved to the first option when it falls off the
/// end, and the trigger shows the option now there.
#[test]
fn a_chooser_takes_options_at_run_time() {
    let read: Vec<String> = ["alpha", "beta", "gamma"].iter().map(|s| format!("{s}.rs")).collect();
    let mut c = fulgurite_widgets::Combobox::<8, String>::new(read.iter().map(String::as_str));
    drop(read);
    assert_eq!((c.list.content.count(), c.as_str()), (3, "alpha.rs"));
    assert!(c.select(2));
    c.set_options(vec![String::from("one"), String::from("two"), String::from("three"), String::from("four")]);
    assert_eq!((c.selected(), c.as_str()), (Some(2), "three"), "the selection is kept by position");
    c.set_options(["solo"]);
    assert_eq!((c.selected(), c.as_str(), c.dropped()), (Some(0), "solo", 0), "a selection past the end moves to the first");
    c.set_options(core::iter::empty::<String>());
    assert_eq!((c.selected(), c.as_str()), (None, ""), "no options, nothing chosen");
}

// ---- the choosers ----------------------------------------------------

#[test]
fn a_picklist_shows_its_selection_in_the_trigger() {
    let p = PickList::new(OPTS);
    assert_eq!(p.selected(), Some(0), "a picklist opens with nothing chosen");
    assert_eq!(p.as_str(), "Apple", "the trigger reads {:?}", p.as_str());
}

#[test]
fn choosing_a_row_closes_the_list_and_updates_the_trigger() {
    let mut p = PickList::new(OPTS);
    p.open();
    let mut st = lay(&mut p);
    assert!(p.is_open(), "setup: the list is not open");
    // Choose the third row through the list itself, then let `layout`
    // take it — which is where a chooser reads its own list.
    let list = &mut p.list.content;
    let ev = Event::PointerUp { x: 0.0, y: 0.0, button: fulgurite::PointerButton::Left };
    let mut cx = EventCtx::for_event(0, ev);
    cx.local = Point { x: 10.0, y: 70.0 };
    list.on_event(&ev, &cx);
    let mut m = fulgurite::cx::BlockMetrics;
    let styles = fulgurite::pass::default_styles(&p);
    {
        let mut lc = fulgurite::LayoutCx::new(&mut m);
        Node::layout(&mut p, &mut lc, VIEW, &styles, &mut st, 0);
    }
    assert_eq!(p.selected(), Some(2), "the choice did not reach the picklist");
    assert_eq!(p.as_str(), "Cherry", "the trigger reads {:?}", p.as_str());
    assert!(!p.is_open(), "choosing a row left the list open");
}

/// Clear the trigger, then type — which is what a person does and what
/// the drive does. **Typing appends at the caret**, like any field, so a
/// combobox opened on "Apple" and typed into reads "Appleban" and
/// matches nothing. `NumberInput` recorded the same lesson in T27.5.
fn query(c: &mut Combobox, text: &str) {
    for _ in 0..32 {
        let ev = Event::Key { key: Key::Backspace, down: true };
        c.on_event(&ev, &EventCtx::for_event(0, ev));
    }
    for ch in text.chars() {
        let ev = Event::Text { ch };
        c.on_event(&ev, &EventCtx::for_event(0, ev));
    }
}

/// A combobox filters as its trigger is **typed in**.
///
/// Typed through `on_event`, not by writing the text — which is the
/// difference the live drive found. Setting the text directly leaves the
/// widget in the "typed" state by construction, so the first version of
/// this test could not have seen a combobox that filtered on its own
/// *selection*.
#[test]
fn a_combobox_filters_on_what_is_typed_into_it() {
    let mut c = Combobox::new(OPTS);
    lay(&mut c);
    query(&mut c, "ban");
    lay(&mut c);
    assert!(c.is_query(), "typing did not make the trigger a query");
    assert_eq!(
        c.list.content.shown(), 1,
        "typing `ban` left {} rows visible of {:?}",
        c.list.content.shown(), OPTS
    );
}

/// **And it does not filter on its own selection.** Choosing "Apple"
/// puts "Apple" in the trigger; filtering on that would leave one row,
/// so re-opening the list would show only what is already chosen and
/// every other option would be unreachable.
#[test]
fn a_combobox_does_not_filter_on_its_selection() {
    let mut c = Combobox::new(OPTS);
    c.select(0);
    lay(&mut c);
    assert_eq!(c.as_str(), "Apple", "setup: the trigger does not hold the selection");
    assert!(!c.is_query(), "a committed selection is not a query");
    assert_eq!(
        c.list.content.shown(), OPTS.len(),
        "a combobox showing `Apple` filtered itself down to {} of {} rows",
        c.list.content.shown(), OPTS.len()
    );
}

/// And choosing again clears a query that was in flight, or the next
/// opening shows the old filter.
#[test]
fn choosing_clears_a_query() {
    let mut c = Combobox::new(OPTS);
    lay(&mut c);
    query(&mut c, "ap");
    lay(&mut c);
    assert_eq!(c.list.content.shown(), 2, "setup: `ap` should leave two rows");
    c.select(2);
    lay(&mut c);
    assert!(!c.is_query());
    assert_eq!(
        c.list.content.shown(), OPTS.len(),
        "choosing left the query's filter in place: {} rows",
        c.list.content.shown()
    );
}

/// A `PickList` does **not** filter — its trigger shows the choice and is
/// read only (M57/B20), not a query. Without this the combobox test passes on an implementation
/// that filters everything.
#[test]
fn a_picklist_does_not_filter() {
    let mut p = PickList::new(OPTS);
    p.trigger.set_str("ban");
    lay(&mut p);
    assert_eq!(
        p.list.content.shown(), OPTS.len(),
        "a picklist filtered on its trigger: {} of {} rows",
        p.list.content.shown(), OPTS.len()
    );
}

/// `on_event` only: this checks the widget's own Escape arm, and **no
/// layout pass runs**, so it cannot see a list that closes and reopens in
/// the same frame — which is what shipped (`docs/widget-audit.md` X5).
/// The pumped check is `fulgurite-shell/tests/chooser_closes.rs`.
#[test]
fn escape_closes_an_open_chooser() {
    let mut p = PickList::new(OPTS);
    p.open();
    let ev = Event::Key { key: Key::Escape, down: true };
    assert!(p.on_event(&ev, &EventCtx::for_event(0, ev)));
    assert!(!p.is_open(), "Escape did not close it");
}

/// A `Menu` has no trigger to show — it is opened by the application.
#[test]
fn a_menu_lays_out_no_trigger() {
    let mut m = Menu::new(OPTS);
    m.open();
    let st = lay(&mut m);
    assert_eq!(st[1].size.h, 0.0, "a menu laid out a trigger {} tall", st[1].size.h);
    assert!(m.is_open());
}

/// The three kinds answer three names, so a sheet can style them apart.
#[test]
fn the_three_kinds_have_three_names() {
    assert_eq!(<PickList as Widget>::KIND, "picklist");
    assert_eq!(<Combobox as Widget>::KIND, "combobox");
    assert_eq!(<Menu as Widget>::KIND, "menu");
}
