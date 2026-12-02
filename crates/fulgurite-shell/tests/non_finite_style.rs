//! M55/T55.5 (R16-F5, R16-F6): a non-finite or negative style length is
//! repaired where it enters, and the frame still works.
//!
//! **What it used to do.** `Patch::apply_to` copied lengths into a
//! `Style` unchecked. One NaN spacing made most of the tree's `NodeState`
//! non-finite, every `contains` against a NaN rect is false, and the
//! window was blank and unclickable with no panic and no diagnostic
//! (the review measured 5 of 6 states non-finite and 0 commands). A
//! negative padding widened the content box instead, so `place` put the
//! buttons outside their parent: painted, and never hit.
//!
//! **Every row asserts that its click landed** — the count moves from 7
//! to 8 — so a row cannot pass by agreeing about a frame in which nothing
//! happened (AGENT.md, "the setup silently did not happen"). The control
//! rows (finite padding, padding 0 and 8) are the accepting direction:
//! the repair must not rewrite a legal value, and each reports zero
//! repairs.

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::style::{Edges, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, NodeState, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::{Button, Label};

#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
struct Bar {
    #[widget_id("dec")]
    dec: Button<Counter, String>,
    #[widget_id("inc")]
    inc: Button<Counter, String>,
}

/// Six nodes, as the review's fixture had: the root, a title, a value, a
/// row and its two buttons.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    #[widget_id("value")]
    value: Label<String>,
    #[widget_id("bar")]
    bar: Bar,
}

#[derive(DeriveApp, Default)]
struct Counter {
    #[tree]
    ui: Ui,
    #[bind(ui.value, "{}")]
    count: i64,
}

fn app() -> Counter {
    let mut c = Counter { count: 7, ..Default::default() };
    c.ui.title.set("tally");
    c.ui.bar.dec.label = "-".to_owned();
    c.ui.bar.inc.label = "+".to_owned();
    c.ui.bar.dec.on_click = Some(|c: &mut Counter, _| c.count -= 1);
    c.ui.bar.inc.on_click = Some(|c: &mut Counter, _| c.count += 1);
    c
}

fn finite(s: &NodeState) -> bool {
    s.pos.x.is_finite() && s.pos.y.is_finite() && s.size.w.is_finite() && s.size.h.is_finite()
}

/// A child whose rect is not inside its parent's (0.5 px of slack for
/// rounding). Hit testing assumes the opposite.
fn escapes(table: &[fulgurite::NodeDesc], st: &[NodeState]) -> usize {
    let mut n = 0;
    for (i, d) in table.iter().enumerate() {
        if d.parent == fulgurite::desc::NO_PARENT {
            continue;
        }
        let (c, p) = (&st[i], &st[d.parent as usize]);
        let inside = c.pos.x >= p.pos.x - 0.5
            && c.pos.y >= p.pos.y - 0.5
            && c.pos.x + c.size.w <= p.pos.x + p.size.w + 0.5
            && c.pos.y + c.size.h <= p.pos.y + p.size.h + 0.5;
        if !inside {
            n += 1;
        }
    }
    n
}

/// One row: the sheet's patch on the nodes `sel` matches, under strategy
/// `I`. A length goes where it is read: spacing and padding on the root,
/// a font size on the labels, a radius on the buttons -- a font size on a
/// column is read by nothing, and a row there would pass today.
fn row<I: Invalidation>(name: &str, sel: Selector, patch: Patch) {
    let strategy = std::any::type_name::<I>().rsplit("::").next().unwrap_or("?");
    let mut host: Host<Counter, fulgurite::Incremental, I> = Host::new(app(), 300, 200);
    host.set_stylesheet(&[Rule::new(sel, patch)]);
    host.pump();

    let table = <Ui as fulgurite::Widget>::SUB_TABLE;
    let bad = host.states.iter().filter(|s| !finite(s)).count();
    let nan_cmds = host
        .list
        .cmds
        .iter()
        .filter(|c| {
            let d = format!("{c:?}");
            d.contains("NaN") || d.contains("inf")
        })
        .count();
    let esc = escapes(table, &host.states);
    let inc = fulgurite::style::index_of_wid(table, "inc").expect("inc exists");
    let s = host.states[inc];
    let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    host.click(x, y);
    let handled = host.pump();
    println!(
        "{name} [{strategy}]: non-finite states: {bad} / {} (bound 0), non-finite commands: \
         {nan_cmds} of {} (bound 0), escapes: {esc} (bound 0), click on #inc at ({x}, {y}): \
         handled {handled}, count 7 -> {} (expected 8)",
        table.len(),
        host.list.len(),
        host.app.count
    );
    assert_eq!(bad, 0, "{name} [{strategy}]: {bad} of {} states are non-finite", table.len());
    assert_eq!(nan_cmds, 0, "{name} [{strategy}]: {nan_cmds} display commands carry a non-finite value");
    assert_eq!(esc, 0, "{name} [{strategy}]: {esc} children lie outside their parent");
    assert!(handled, "{name} [{strategy}]: the click on #inc was not handled");
    assert_eq!(host.app.count, 8, "{name} [{strategy}]: the click on #inc did not land");
}

const ROOT: Selector = Selector::Kind("Ui");

macro_rules! rows {
    ($($test:ident: $sel:expr, $patch:expr;)*) => {$(
        #[test]
        fn $test() {
            let name = stringify!($test);
            row::<Everything>(name, $sel, $patch);
            row::<Boundaries<256>>(name, $sel, $patch);
        }
    )*};
}

rows! {
    nan_spacing: ROOT, Patch::new().spacing(f32::NAN);
    infinite_padding: ROOT, Patch::new().padding(Edges::all(f32::INFINITY));
    nan_padding: ROOT, Patch::new().padding(Edges::all(f32::NAN));
    nan_font_size: Selector::Kind("label"), Patch::new().font_size(f32::NAN);
    nan_radius: Selector::Kind("button"), Patch::new().radius(f32::NAN);
    negative_padding: ROOT, Patch::new().padding(Edges::all(-50.0));
    // M95/T95.6 (R-i-style-1): a negative font size was judged only by
    // whether it is finite, so it was neither repaired nor reported.
    negative_font_size: Selector::Kind("label"), Patch::new().font_size(-12.0);
}

/// **M95/T95.6 (R-i-style-1): a negative font size is reported as a
/// repair, `W1012`**, as a negative padding is; a font size of 0 is legal
/// and is not. Through the `lint` feature, the one that keeps findings.
#[cfg(feature = "lint")]
#[test]
fn a_negative_font_size_is_reported() {
    let found = |px: f32| {
        let mut host: Host<Counter> = Host::new(app(), 300, 200);
        host.set_stylesheet(&[Rule::new(Selector::Kind("label"), Patch::new().font_size(px))]);
        host.pump();
        let r: Vec<String> = host
            .sheet_findings()
            .iter()
            .filter_map(|f| match f.issue {
                fulgurite::style::SheetIssue::Repaired(r) => Some(r.field.to_owned()),
                _ => None,
            })
            .collect();
        println!("font_size {px}: repairs reported {r:?}");
        r
    };
    assert_eq!(found(-12.0), vec!["font_size".to_owned()], "a negative font size was not reported");
    assert!(found(0.0).is_empty(), "a font size of 0 was reported");
}

/// The accepting direction: legal values pass untouched.
#[test]
fn finite_rows_are_untouched() {
    for p in [0.0, 8.0] {
        row::<Everything>("finite padding", ROOT, Patch::new().padding(Edges::all(p)));
        row::<Boundaries<256>>("finite padding", ROOT, Patch::new().padding(Edges::all(p)));
    }
    row::<Everything>("finite spacing", ROOT, Patch::new().spacing(6.0));
    row::<Boundaries<256>>("finite spacing", ROOT, Patch::new().spacing(6.0));
    let label = || Selector::Kind("label");
    row::<Everything>("finite font size", label(), Patch::new().font_size(15.0));
    row::<Boundaries<256>>("finite font size", label(), Patch::new().font_size(15.0));
    let button = || Selector::Kind("button");
    row::<Everything>("finite radius", button(), Patch::new().radius(4.0));
    row::<Boundaries<256>>("finite radius", button(), Patch::new().radius(4.0));
}

/// **A measurer that answers NaN** — M92/T92.96, R-g-robust-10. The
/// lengths above enter through a `Patch` and are repaired there; a
/// measurer's answer entered unchecked, and in a release build a NaN one
/// blanked the frame with no signal (a debug build stopped at
/// `pass::debug_assert_finite`). The layout pass holds every answer
/// finite and non-negative, and counts each repair where the host can
/// read it ([`Host::layout_repairs`], and `app.diagnostics`'
/// `layout_repairs`), in either build.
///
/// The NaN is the measurer's answer for `"tally"` only, so the row's
/// other labels are measured honestly and the click below still has a
/// button to land on.
#[test]
fn a_measurer_answering_nan_is_repaired_and_counted() {
    use fulgurite::cx::{BlockMetrics, TextMeasure};
    use fulgurite::desc::Size;
    struct Nan(BlockMetrics);
    impl TextMeasure for Nan {
        fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
            if text == "tally" {
                return Size { w: f32::NAN, h: f32::NAN };
            }
            self.0.measure(text, size, max_w)
        }
    }
    fn run<I: Invalidation>() {
        let strategy = std::any::type_name::<I>().rsplit("::").next().unwrap_or("?");
        let mut host: Host<Counter, fulgurite::Incremental, I> = Host::new(app(), 300, 200);
        let mut m = Nan(BlockMetrics);
        host.pump_with(&mut m);
        let table = <Ui as fulgurite::Widget>::SUB_TABLE;
        let bad = host.states.iter().filter(|s| !finite(s)).count();
        let repairs = host.layout_repairs();
        let inc = fulgurite::style::index_of_wid(table, "inc").expect("inc exists");
        let s = host.states[inc];
        let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
        host.click(x, y);
        let handled = host.pump_with(&mut m);
        println!(
            "NaN measurer [{strategy}]: non-finite states {bad} / {} (bound 0); repairs counted {repairs} \
             (bound >= 1); click on #inc: handled {handled}, count 7 -> {} (expected 8)",
            table.len(),
            host.app.count
        );
        assert_eq!(bad, 0, "[{strategy}] a NaN measurer left {bad} non-finite states");
        assert!(repairs >= 1, "[{strategy}] a NaN measurer was repaired with no count");
        assert!(handled && host.app.count == 8, "[{strategy}] the click on #inc did not land");
    }
    run::<Everything>();
    run::<Boundaries<256>>();

    // The accepting direction: an honest measurer is repaired nowhere.
    let mut host: Host<Counter> = Host::new(app(), 300, 200);
    host.pump_with(&mut BlockMetrics);
    println!("honest measurer: repairs {} (bound 0)", host.layout_repairs());
    assert_eq!(host.layout_repairs(), 0, "an honest measurer's answers were counted as repairs");
}

/// **M95/T95.6 (R-i-style-1), the layout half, under a real face**: the
/// block stand-in measures a negative size as nothing, but the shell's
/// measurer answered about 1.8e19 px for one, so the title took the whole
/// offer and laid the next sibling outside the window. Measured with the
/// pinned face, as a window measures.
#[cfg(feature = "fonts")]
#[test]
fn a_negative_font_size_lays_out_under_a_face() {
    #[path = "fonts/pinned.rs"]
    mod pinned;
    let font = fulgurite_shell::text::FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let mut m = fulgurite_shell::text::FontMetrics::new(font);
    let table = <Ui as fulgurite::Widget>::SUB_TABLE;
    let value = fulgurite::style::index_of_wid(table, "value").expect("value exists");
    let mut placed = Vec::new();
    for px in [12.0f32, -12.0] {
        let mut host: Host<Counter> = Host::new(app(), 300, 200);
        host.set_stylesheet(&[Rule::new(Selector::Id("title"), Patch::new().font_size(px))]);
        host.pump_with(&mut m);
        let v = host.states[value];
        let esc = escapes(table, &host.states);
        println!("#title font_size {px}: #value at ({}, {}) {}x{}, escapes {esc} (bound 0)", v.pos.x, v.pos.y, v.size.w, v.size.h);
        placed.push((px, v.pos.y + v.size.h <= 200.0 && v.size.h > 0.0, esc));
    }
    for (px, inside, esc) in placed {
        assert!(inside, "#title font_size {px}: #value is not inside the window");
        assert_eq!(esc, 0, "#title font_size {px}: {esc} children lie outside their parent");
    }
}
