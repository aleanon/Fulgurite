//! **`:hovered` and `:selected` on a row** — M64/T64.15
//! (`docs/lss-selectors-decision.md` §7, `docs/plan-lss-parity.md` T64.15).
//!
//! A rule on a row template's root, colours only, is lowered to the
//! template's row looks (`arena::RowLooks`), which `Repeat` writes into the
//! lit row's own state after its layout, in place of its tint. These drive
//! a real `Host` with the agent attached, under both strategies, and read
//! what the frame drew: the `RoundedRect` in the rule's colour, against the
//! box the row's data index puts it at — computed from the geometry, not
//! from the repeater's ring, so a look written into the wrong slot is a
//! look on the wrong row, named.
//!
//! - hovering a row paints its look on that row and on no other, a move
//!   moves it and leaving the list takes it away;
//! - selecting another row moves the selected look, and a row both
//!   hovered and selected takes the rule the cascade's order puts last;
//! - a scrolled repeater, whose window is a rotated ring, paints the look
//!   on the row under the pointer (M56's ring-index defect);
//! - the journal's damage for a hover move is the two rows' boxes, 1.00×,
//!   where the widget's own tint (no rule) damaged the whole list;
//! - a more specific rule that names no state still wins in the look, and
//!   a palette role in a row rule follows `Host::set_palette`;
//! - `W1010` is silent on a row rule a `Repeat`'s root takes, reports one
//!   whose subject is a `List`'s root (no row state there), and reports a
//!   `width` in a row rule as unread.
//!
//! Each prints its quantity beside its bound.

use fulgurite::display::{Cmd, Color};
use fulgurite::hatch::List;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::repeat::Repeat;
use fulgurite::retain::Incremental;
use fulgurite::style::{Complex, Length, Palette, Patch, Role, Rule, Selector, SheetIssue, Simple, StateSet, Stylesheet};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_agent::{Agent, FrameTiming, TreeMut, TreeRef};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Label;
use serde_json::{json, Value};

/// A row: a container whose root carries `row` (and, for the specificity
/// case, `zebra` and `tall`), holding a label that shrinks to its text, so
/// the right of the row is the root's own background.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
#[widget_class("row", "zebra", "tall")]
struct Row {
    cell: Label<String>,
}

fn bind(r: &mut Row, i: usize, _: &()) {
    fulgurite::bind::format_into(&mut r.cell, format_args!("{i}"));
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("list")]
    list: Repeat<Row, ()>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const ROWS: usize = 100;
const EXTENT: f32 = 20.0;
const W: u32 = 200;
const H: u32 = 120;

const REST: Color = Color(250, 250, 250, 255);
const HOT: Color = Color(200, 30, 30, 255);
const SEL: Color = Color(30, 30, 200, 255);
const FIXED: Color = Color(30, 160, 30, 255);

const ROW: Selector = Selector::Class("row");
const ROW_HOVERED: Selector = Selector::Complex(&Complex::new(&[Simple::Class("row"), Simple::State(StateSet::HOVERED)], &[]));
const ROW_SELECTED: Selector = Selector::Complex(&Complex::new(&[Simple::Class("row"), Simple::State(StateSet::SELECTED)], &[]));
/// Three classes and no state: more specific than `.row:hovered`'s two.
const ROW_SPECIFIC: Selector =
    Selector::Complex(&Complex::new(&[Simple::Class("row"), Simple::Class("zebra"), Simple::Class("tall")], &[]));

fn sheet() -> Vec<Rule> {
    let mut s = vec![
        Rule::new(ROW, Patch::new().background(REST).height(Length::Fixed(EXTENT))),
        Rule::new(ROW_HOVERED, Patch::new().background(HOT)),
        // After the hover rule, at the same specificity: a row both hovered
        // and selected takes this one.
        Rule::new(ROW_SELECTED, Patch::new().background(SEL)),
    ];
    Stylesheet::sort(&mut s);
    s
}

/// The rest colour alone: the widget's own tint is what marks a row.
fn tint_sheet() -> Vec<Rule> {
    vec![Rule::new(ROW, Patch::new().background(REST).height(Length::Fixed(EXTENT)))]
}

fn idx() -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "list").unwrap()
}

fn host<I: Invalidation + Default>(rules: &[Rule]) -> (Host<App, Incremental, I>, Agent) {
    let mut app = App::default();
    app.ui.list = Repeat::new(ROWS, EXTENT, bind);
    let mut h: Host<App, Incremental, I> = Host::new(app, W, H);
    h.set_stylesheet(rules);
    h.pump();
    h.pump();
    let mut agent = Agent::new();
    frame_done(&mut h, &mut agent);
    (h, agent)
}

fn frame_done<I: Invalidation>(h: &mut Host<App, Incremental, I>, agent: &mut Agent) {
    let mut t = TreeMut::of_root(h.app.tree_mut(), &h.styles, &h.states, None);
    agent.frame_done(&mut t, FrameTiming::passes(1, 1));
}

fn ask<I: Invalidation>(h: &Host<App, Incremental, I>, agent: &Agent, method: &str, params: Value) -> Value {
    let tree = TreeRef::of_root(h.app.tree(), &h.styles, &h.states);
    let resp = agent.dispatch(&tree, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }));
    assert!(resp.get("error").is_none(), "unexpected error: {resp}");
    resp["result"].clone()
}

/// Data row `r`'s box, from the geometry alone: the list's origin, the
/// row's index times the extent, less the scroll. Not from the ring.
fn row_box<I: Invalidation>(h: &Host<App, Incremental, I>, r: usize) -> [f32; 4] {
    let l = h.states[idx()];
    let off = fulgurite::widget::Node::scroll_offset(&h.app.ui.list).unwrap_or(0.0);
    let y = l.pos.y + r as f32 * EXTENT - off;
    [l.pos.x, y, l.pos.x + l.size.w, y + EXTENT]
}

/// The data rows the frame drew in `c`: each `RoundedRect` of that colour,
/// matched to the row whose box it is. A rect of the colour that is no
/// row's box is reported as `None`.
fn rows_in<I: Invalidation>(h: &Host<App, Incremental, I>, c: Color) -> Vec<Option<usize>> {
    let first = h.app.ui.list.first_row();
    let len = h.app.ui.list.window_len();
    h.list
        .cmds
        .iter()
        .filter_map(|cmd| match cmd {
            Cmd::RoundedRect { rect, color, .. } if *color == c => Some(*rect),
            _ => None,
        })
        .map(|rect| (first..first + len).find(|&r| row_box(h, r).iter().zip(rect).all(|(a, b)| (a - b).abs() < 0.01)))
        .collect()
}

/// Move the pointer to data row `r`'s right end (past its label) and pump;
/// asserts the move landed on that row.
fn hover_row<I: Invalidation>(h: &mut Host<App, Incremental, I>, r: usize) {
    let b = row_box(h, r);
    h.post(Event::PointerMove { x: b[2] - 4.0, y: (b[1] + b[3]) / 2.0 });
    h.pump();
    assert_eq!(h.app.ui.list.hot(), Some(r), "setup: the pointer is not over row {r}");
}

fn hover_paints_the_hovered_row_only<I: Invalidation + Default>() {
    let (mut h, _) = host::<I>(&sheet());
    let strategy = h.strategy();
    assert!(h.app.ui.list.row_looks().hovers(), "{strategy}: setup: the sheet gave a hovered row no look");
    assert_eq!(rows_in(&h, HOT), vec![], "{strategy}: a row is drawn hot before the pointer arrived");
    for r in [2, 3, 1] {
        hover_row(&mut h, r);
        let hot = rows_in(&h, HOT);
        let rest = rows_in(&h, REST);
        println!("{strategy}: hovering row {r}: drawn hot {hot:?}; {} rows at rest", rest.len());
        assert_eq!(hot, vec![Some(r)], "{strategy}: the hovered look is not on row {r} alone");
        assert!(!rest.contains(&Some(r)), "{strategy}: row {r} is drawn at rest as well");
        assert_eq!(rest.len(), h.app.ui.list.window_len() - 1, "{strategy}: a row left hovered kept its look");
    }
    h.post(Event::PointerLeft);
    h.pump();
    assert_eq!(rows_in(&h, HOT), vec![], "{strategy}: the pointer left and a row kept its hovered look");
}

#[test]
fn hovering_a_row_paints_its_look_on_that_row_only_everything() {
    hover_paints_the_hovered_row_only::<Everything>();
}

#[test]
fn hovering_a_row_paints_its_look_on_that_row_only_boundaries() {
    hover_paints_the_hovered_row_only::<Boundaries<256>>();
}

fn select<I: Invalidation>(h: &mut Host<App, Incremental, I>, r: Option<usize>) {
    h.app.ui.list.current = r;
    assert!(h.invalidate("list"), "setup: `#list` is not addressable");
    h.pump();
}

fn selecting_moves_the_selected_look<I: Invalidation + Default>() {
    let (mut h, _) = host::<I>(&sheet());
    let strategy = h.strategy();
    for r in [1, 4] {
        select(&mut h, Some(r));
        let sel = rows_in(&h, SEL);
        println!("{strategy}: selecting row {r}: drawn selected {sel:?}");
        assert_eq!(sel, vec![Some(r)], "{strategy}: the selected look is not on row {r} alone");
    }
    // Hovered and selected: the selected rule is last at its specificity.
    hover_row(&mut h, 4);
    let (sel, hot) = (rows_in(&h, SEL), rows_in(&h, HOT));
    println!("{strategy}: row 4 hovered and selected: selected {sel:?}, hot {hot:?}");
    assert_eq!((sel, hot), (vec![Some(4)], vec![]), "{strategy}: a hovered selected row is not the later rule's");
    hover_row(&mut h, 2);
    let (sel, hot) = (rows_in(&h, SEL), rows_in(&h, HOT));
    println!("{strategy}: hover moved to 2: selected {sel:?}, hot {hot:?}");
    assert_eq!((sel, hot), (vec![Some(4)], vec![Some(2)]), "{strategy}: the two looks did not part");
    select(&mut h, None);
    assert_eq!(rows_in(&h, SEL), vec![], "{strategy}: a cleared selection kept its look");
}

#[test]
fn selecting_another_row_moves_the_selected_look_everything() {
    selecting_moves_the_selected_look::<Everything>();
}

#[test]
fn selecting_another_row_moves_the_selected_look_boundaries() {
    selecting_moves_the_selected_look::<Boundaries<256>>();
}

/// **The ring** (M56's defect): scrolled three rows into a window of six,
/// data row `first + k` lives in slot `(first + k) % 6`, not slot `k`.
fn a_scrolled_list_paints_the_right_row<I: Invalidation + Default>() {
    let (mut h, _) = host::<I>(&sheet());
    let strategy = h.strategy();
    let l = h.states[idx()];
    h.post(Event::Scroll { x: l.pos.x + 10.0, y: l.pos.y + 10.0, dx: fulgurite::Pan::ZERO, dy: -3.0 * EXTENT });
    h.pump();
    let (first, len) = (h.app.ui.list.first_row(), h.app.ui.list.window_len());
    println!("{strategy}: scrolled: first row {first}, window {len}, first % len = {}", first % len.max(1));
    assert!(len > 1 && first % len != 0, "{strategy}: setup: the ring did not rotate (first {first}, window {len})");
    for r in [first + 1, first + 2] {
        hover_row(&mut h, r);
        let hot = rows_in(&h, HOT);
        println!("{strategy}: hovering row {r}: drawn hot {hot:?}");
        assert_eq!(hot, vec![Some(r)], "{strategy}: a scrolled list drew the hovered look on {hot:?}, not on row {r}");
    }
    select(&mut h, Some(first + 3));
    let sel = rows_in(&h, SEL);
    println!("{strategy}: selected row {}: drawn selected {sel:?}", first + 3);
    assert_eq!(sel, vec![Some(first + 3)], "{strategy}: a scrolled list drew the selected look on {sel:?}, not on row {}", first + 3);
}

#[test]
fn a_scrolled_repeater_paints_the_look_on_the_right_row_everything() {
    a_scrolled_list_paints_the_right_row::<Everything>();
}

#[test]
fn a_scrolled_repeater_paints_the_look_on_the_right_row_boundaries() {
    a_scrolled_list_paints_the_right_row::<Boundaries<256>>();
}

/// The journal's damage since `since`: its regions and their summed area.
fn damage<I: Invalidation>(h: &Host<App, Incremental, I>, agent: &Agent, since: u64) -> (Vec<[f64; 4]>, f64) {
    let d = ask(h, agent, "ui.lastDamage", json!({ "since": since }));
    let regions: Vec<[f64; 4]> = d["regions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let v: Vec<f64> = r.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            [v[0], v[1], v[2], v[3]]
        })
        .collect();
    let area = regions.iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum();
    (regions, area)
}

/// One hover move, from row 2 to row 3, with the agent attached: its
/// damage, the two rows' area, and the list's.
fn hover_move_damage(rules: &[Rule]) -> (Vec<[f64; 4]>, f64, f64, f64) {
    let (mut h, mut agent) = host::<Boundaries<256>>(rules);
    hover_row(&mut h, 2);
    frame_done(&mut h, &mut agent);
    let since = ask(&h, &agent, "ui.lastChange", json!({}))["frame"].as_u64().unwrap();
    hover_row(&mut h, 3);
    frame_done(&mut h, &mut agent);
    let (regions, area) = damage(&h, &agent, since);
    let rows: f64 = [2, 3].iter().map(|&r| {
        let b = row_box(&h, r);
        ((b[2] - b[0]) * (b[3] - b[1])) as f64
    }).sum();
    let l = h.states[idx()];
    (regions, area, rows, (l.size.w * l.size.h) as f64)
}

#[test]
fn a_hover_move_damages_the_two_rows_and_nothing_else() {
    // The control: a sheet change that recolours every row, so the
    // quantity below can exceed the two rows' boxes, and is seen to.
    let (mut h, mut agent) = host::<Boundaries<256>>(&sheet());
    let since = ask(&h, &agent, "ui.lastChange", json!({}))["frame"].as_u64().unwrap();
    let mut all = sheet();
    all[0] = Rule::new(ROW, Patch::new().background(FIXED).height(Length::Fixed(EXTENT)));
    Stylesheet::sort(&mut all);
    h.set_stylesheet(&all);
    h.pump();
    frame_done(&mut h, &mut agent);
    let (regions, area) = damage(&h, &agent, since);
    let rows: f64 = [2, 3].iter().map(|&r| {
        let b = row_box(&h, r);
        ((b[2] - b[0]) * (b[3] - b[1])) as f64
    }).sum();
    println!("control, every row recoloured: damage {regions:?}, {area} px² ({:.2}x two rows' {rows} px²)", area / rows);
    assert!(area > rows * 2.0, "setup: recolouring every row damaged no more than two rows, so the bound cannot fail");

    let (regions, area, rows, list) = hover_move_damage(&sheet());
    println!(
        "the row look: damage {regions:?}, {area} px² against the two rows' {rows} px² ({:.2}x), the list's {list}",
        area / rows
    );
    assert!(area > 0.0, "a hover move damaged nothing");
    assert!(
        (area / rows - 1.0).abs() < 1e-6,
        "a hover move's damage is {:.2}x the two rows' boxes: {regions:?}",
        area / rows
    );

    // The widget's own tint, with no rule, printed beside it: the journal
    // signs a repeater's rows apart whatever draws them.
    let mut app = App::default();
    app.ui.list = Repeat::new(ROWS, EXTENT, bind);
    app.ui.list.hover_rows = true;
    let mut h: Host<App, Incremental, Boundaries<256>> = Host::new(app, W, H);
    h.set_stylesheet(&tint_sheet());
    h.pump();
    h.pump();
    let mut agent = Agent::new();
    frame_done(&mut h, &mut agent);
    hover_row(&mut h, 2);
    frame_done(&mut h, &mut agent);
    let since = ask(&h, &agent, "ui.lastChange", json!({}))["frame"].as_u64().unwrap();
    hover_row(&mut h, 3);
    frame_done(&mut h, &mut agent);
    let (regions, area) = damage(&h, &agent, since);
    println!("the widget's tint, no rule: damage {regions:?}, {area} px² ({:.2}x)", area / rows);
}

/// **The order is the cascade's**: a rule more specific than the row rule
/// and naming no state still wins in the look, which is still present (so
/// the tint stays off); and a palette role follows `set_palette`.
#[test]
fn a_look_resolves_in_the_cascades_order_and_follows_the_palette() {
    let mut rules = sheet();
    rules.push(Rule::new(ROW_SPECIFIC, Patch::new().background(FIXED)));
    rules.push(Rule::new(ROW_SELECTED, Patch::new().border_color_role(Role::Accent)));
    Stylesheet::sort(&mut rules);
    let (mut h, _) = host::<Boundaries<256>>(&rules);
    let looks = *h.app.ui.list.row_looks();
    let hovered = looks.get(true, false).copied();
    println!("hovered look under a more specific stateless rule: {hovered:?}");
    assert_eq!(hovered.map(|l| l.bg), Some(FIXED), "a row rule beat a more specific rule that names no state");
    hover_row(&mut h, 2);
    assert_eq!(rows_in(&h, FIXED).len(), h.app.ui.list.window_len(), "the more specific rule is not on every row");

    let accent = |h: &Host<App, Incremental, Boundaries<256>>| h.app.ui.list.row_looks().get(false, true).map(|l| l.border);
    let light = accent(&h);
    h.set_palette(Palette::DARK);
    h.pump();
    let dark = accent(&h);
    println!("selected look's border: light {light:?}, dark {dark:?} (the dark palette's accent {:?})", Palette::DARK.accent);
    assert_eq!(light, Some(Palette::LIGHT.accent), "setup: the role did not resolve against the light palette");
    assert_eq!(dark, Some(Palette::DARK.accent), "a row look's palette role did not follow set_palette");
}

/// A `List` of the same row: its rows have no hovered or selected state.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ListUi {
    #[widget_id("items")]
    items: List<Row>,
}

/// What `W1010` finds in `rules` over `tree`.
fn lint<W: Widget>(tree: &mut W, rules: &[Rule]) -> Vec<fulgurite::style::SheetFinding> {
    let mut out = Vec::new();
    fulgurite::style::lint_sheet_deep(tree, Stylesheet::new(rules), &mut |f| out.push(f));
    out
}

#[test]
fn the_lint_takes_a_row_rule_on_a_repeaters_root_and_no_other() {
    let mut ui = Ui { list: Repeat::new(ROWS, EXTENT, bind) };
    // The repeater's arena exists before its first layout: the cascade
    // sizes the style row on the way in.
    let mut styles = fulgurite::pass::default_styles(&ui);
    let hovered = [Rule::new(ROW_HOVERED, Patch::new().background(HOT))];
    fulgurite::style::cascade_deep(&mut ui, Stylesheet::new(&hovered), &mut styles);
    let found = lint(&mut ui, &hovered);
    println!("a row rule on a Repeat's root: {found:?}");
    assert!(found.is_empty(), "W1010 reported a row rule a Repeat's root takes: {found:?}");

    let wide = [Rule::new(ROW_HOVERED, Patch::new().background(HOT).width(Length::Fixed(10.0)))];
    let found = lint(&mut ui, &wide);
    println!("a row rule setting a width: {found:?}");
    assert!(
        matches!(found.as_slice(), [f] if matches!(f.issue, SheetIssue::Unread(u) if u.contains(fulgurite::style::Fields::WIDTH))),
        "W1010 did not report a row rule's width as unread: {found:?}"
    );

    let mut list = ListUi { items: List::new(vec![Row::default()]) };
    let found = lint(&mut list, &hovered);
    println!("the same rule on a List's root: {found:?}");
    assert!(
        matches!(found.as_slice(), [f] if f.issue == SheetIssue::Unmatched),
        "W1010 took a row rule on a List's root, whose rows have no state: {found:?}"
    );
}

/// **`Select` takes the looks through its `Repeat`**: its rows are
/// `selectrow` buttons, so `selectrow:hovered` and `selectrow:selected`
/// are its rules; `Select::current` is the selected row.
mod select {
    use super::*;
    use fulgurite_widgets::select::Row as SelRow;
    use fulgurite_widgets::Select;

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct SelUi {
        #[widget_id("sel")]
        sel: Select<SelApp, ()>,
    }

    #[derive(DeriveApp, Default)]
    struct SelApp {
        #[tree]
        ui: SelUi,
    }

    fn bind(r: &mut SelRow<SelApp>, i: usize, _: &()) {
        r.label.clear();
        r.label.push_str(["Apple", "Banana", "Cherry"][i]);
    }

    const HOVERED: Selector = Selector::Complex(&Complex::new(&[Simple::Kind("selectrow"), Simple::State(StateSet::HOVERED)], &[]));
    const SELECTED: Selector = Selector::Complex(&Complex::new(&[Simple::Kind("selectrow"), Simple::State(StateSet::SELECTED)], &[]));

    /// Data row `r`'s drawn box, from the menu's window (three rows, so the
    /// ring has not rotated and window position is data row).
    fn row_rect(h: &Host<SelApp>, r: usize) -> [f32; 4] {
        let s = h.app.ui.sel.menu.content.instance_state(r, 0);
        [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h]
    }

    fn drawn(h: &Host<SelApp>, c: Color) -> Vec<[f32; 4]> {
        h.list
            .cmds
            .iter()
            .filter_map(|cmd| match cmd {
                Cmd::RoundedRect { rect, color, .. } if *color == c => Some(*rect),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_selects_rows_take_their_looks() {
        let mut app = SelApp::default();
        app.ui.sel = Select::new(3, 30.0, bind);
        app.ui.sel.menu.open = true;
        app.ui.sel.current = Some(1);
        let mut h: Host<SelApp> = Host::new(app, 300, 300);
        let mut rules = vec![Rule::new(HOVERED, Patch::new().background(HOT)), Rule::new(SELECTED, Patch::new().background(SEL))];
        Stylesheet::sort(&mut rules);
        h.set_stylesheet(&rules);
        h.pump();
        h.pump();
        let sel = drawn(&h, SEL);
        println!("selected row 1 at {:?}: drawn selected {sel:?}", row_rect(&h, 1));
        assert_eq!(sel, vec![row_rect(&h, 1)], "Select's current row is not drawn in the selected look");
        let b = row_rect(&h, 2);
        h.post(Event::PointerMove { x: (b[0] + b[2]) / 2.0, y: (b[1] + b[3]) / 2.0 });
        h.pump();
        let hot = drawn(&h, HOT);
        println!("hovering row 2 at {b:?}: hot {:?}, drawn hot {hot:?}", h.app.ui.sel.menu.content.hot());
        assert_eq!(h.app.ui.sel.menu.content.hot(), Some(2), "setup: the pointer is not over row 2");
        assert_eq!(hot, vec![b], "Select's hovered row is not drawn in the hovered look");
    }
}
