//! **Every action the platform tree advertises lands on its node** —
//! M99/T99.7 (`docs/plan-review-fixes-a78486f0.md`, R8 §3 E; the family
//! gate for R-n-shell-1 and R-n-shell-3).
//!
//! `Session::a11y_action` answers a `bool`, which says whether the action
//! was routed, not where it went: a row's Click was a press and a release
//! at the row's centre, answered `true` wherever that centre lay. So the
//! oracle here is never the answer (rule 14). It is what dispatch did:
//! the nodes the pass recorded as having taken the input
//! (`Host::take_consumed`), the published state the action names, and,
//! on this file's own fixture, the application's per-row counters.
//!
//! - [`a_rows_click_presses_that_row_and_nothing_under_it`]: R8's showing
//!   and the cases its fixture lacked (rule 16) — a row half out of its
//!   scroller with a control under the clipped half, a row wholly
//!   scrolled away, a repeater's row half past its box, and a control
//!   covering a row's centre.
//! - [`every_advertised_action_lands_on_its_node`]: the catalogue
//!   (`crates/fulgurite-widgets/tests/catalogue`) plus that fixture, every
//!   node of `Session::a11y_tree` and every action it advertises, each on
//!   a fresh session, judged by [`landed`].
//!
//! **What it cannot see**: a nested instance (a row inside a row), whose
//! id encodes a path and not a row, so it cannot be decoded; such ids are
//! refused and printed as undecodable, against a stated bound. A hidden
//! node is refused by design and is not in the domain (printed).

#![cfg(all(feature = "a11y", feature = "session"))]

#[path = "../../fulgurite-widgets/tests/catalogue/mod.rs"]
mod catalogue;

use fulgurite::observe::accesskit::{Action as Ak, ActionRequest, Node as AkNode, NodeId, TreeId};
use fulgurite::repeat::Repeat;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::widget::Widget;
use fulgurite::{App, Color, EventCtx, List, StaticTree};
use fulgurite_shell::session::{Crashing, Local, Session};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Button;
use fulgurite_widgets::ScrollView;

const PAGE: Color = Color(255, 255, 255, 255);

/// Ten 34 px rows in an 80 px scroller, then the control a misplaced
/// press finds under it; a repeater of 34 px rows in an 80 px box, then
/// another; and a list with a control stacked over its first row.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct RowsUi {
    #[widget_id("scroll")]
    scroll: ScrollView<List<Button<RowsApp, String>>>,
    #[widget_id("delete")]
    delete: Button<RowsApp, String>,
    #[widget_id("rep")]
    rep: Repeat<Button<RowsApp, String>, ()>,
    #[widget_id("after")]
    after: Button<RowsApp, String>,
    #[widget_id("stack")]
    stack: Covered,
    /// A link is a row of its paragraph: the same id, the same walk.
    #[widget_id("doc")]
    doc: fulgurite_widgets::LinkedMarkdown<RowsApp>,
    /// A seek wired to the application, which owns the position.
    #[widget_id("clip")]
    clip: fulgurite_widgets::Video<RowsApp>,
}

#[derive(StaticTree, Default)]
#[widget(stack)]
struct Covered {
    #[widget_id("under")]
    under: List<Button<RowsApp, String>>,
    #[widget_id("cover")]
    cover: Button<RowsApp, String>,
}

#[derive(fulgurite::App, Default)]
struct RowsApp {
    #[tree]
    ui: RowsUi,
    /// Presses per row of `#scroll`, `#rep` and `#under`, by `ctx.row`.
    scroll: [u32; 10],
    rep: [u32; 10],
    under: [u32; 3],
    /// The controls a misplaced press reaches.
    delete: u32,
    after: u32,
    cover: u32,
    /// Activations per link, by `ctx.row`.
    links: [u32; 2],
}

fn row_button(label: String, f: fn(&mut RowsApp, &EventCtx)) -> Button<RowsApp, String> {
    let mut b = Button::<RowsApp, String>::default();
    b.label = label;
    b.on_click = Some(f);
    b
}

fn rep_row(b: &mut Button<RowsApp, String>, i: usize, _: &()) {
    b.label.clear();
    b.label.push_str(["r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9"][i]);
    b.on_click = Some(|a: &mut RowsApp, c: &EventCtx| a.rep[c.row.unwrap() as usize] += 1);
}

fn rows_app() -> RowsApp {
    let mut a = RowsApp::default();
    let rows = (0..10).map(|k| row_button(format!("row {k}"), |a: &mut RowsApp, c: &EventCtx| a.scroll[c.row.unwrap() as usize] += 1)).collect();
    a.ui.scroll = ScrollView::new(List::new(rows));
    a.ui.delete = row_button("Delete everything".into(), |a: &mut RowsApp, _| a.delete += 1);
    a.ui.rep = Repeat::new(10, 34.0, rep_row);
    a.ui.after = row_button("After".into(), |a: &mut RowsApp, _| a.after += 1);
    let under = (0..3).map(|k| row_button(format!("under {k}"), |a: &mut RowsApp, c: &EventCtx| a.under[c.row.unwrap() as usize] += 1)).collect();
    a.ui.stack.under = List::new(under);
    a.ui.stack.cover = row_button("Cover".into(), |a: &mut RowsApp, _| a.cover += 1);
    a.ui.doc = fulgurite_widgets::LinkedMarkdown::linked("see [one](https://a.example) or [two](https://b.example)");
    a.ui.doc.on_link = Some(|a: &mut RowsApp, c: &EventCtx| a.links[c.row.unwrap() as usize] += 1);
    a.ui.clip = fulgurite_widgets::Video::new(fulgurite::ImageId(1), fulgurite::Size { w: 16.0, h: 16.0 });
    a.ui.clip.duration_ms = 65_000;
    a.ui.clip.position_ms = 5_000;
    a.ui.clip.set_label("A clip");
    a.ui.clip.play.on_click = Some(|a: &mut RowsApp, _: &EventCtx| a.ui.clip.playing = !a.ui.clip.playing);
    a.ui.clip.on_seek = Some(|a: &mut RowsApp, c: &EventCtx| {
        if let Some(f) = fulgurite_widgets::seek_fraction(c) {
            a.ui.clip.position_ms = (f * a.ui.clip.duration_ms as f32) as u32;
        }
    });
    a
}

fn fixed(w: f32, h: f32) -> Patch {
    Patch::new().width(Length::Fixed(w)).height(Length::Fixed(h))
}

/// The fixture's sizes: the scroller and the repeater 80 px tall, every
/// button 34 px, and the cover small enough to sit inside the first row.
fn rows_sheet() -> &'static [Rule] {
    Box::leak(
        vec![
            Rule::new(Selector::Id("scroll"), fixed(200.0, 80.0)),
            Rule::new(Selector::Id("rep"), fixed(200.0, 80.0)),
            Rule::new(Selector::Id("delete"), fixed(200.0, 34.0)),
            Rule::new(Selector::Id("after"), fixed(200.0, 34.0)),
            Rule::new(Selector::Id("cover"), fixed(60.0, 20.0)),
            Rule::new(Selector::Kind("button"), Patch::new().height(Length::Fixed(34.0))),
        ]
        .into_boxed_slice(),
    )
}

fn session<A: App + 'static>(app: A, sheet: &'static [Rule], w: u32, h: u32) -> Local<A, Crashing> {
    let host: Host<A> = Host::new(app, w, h);
    let mut s = Local::from_host(host, "a11y-actions", PAGE, Crashing);
    s.host.set_stylesheet(sheet);
    for _ in 0..3 {
        s.frame(16.0, w, h);
    }
    s
}

fn node(s: &Local<impl App + 'static, Crashing>, id: u64) -> Option<AkNode> {
    s.a11y_tree()?.update.nodes.into_iter().find(|(k, _)| k.0 == id).map(|(_, n)| n)
}

fn table_id<T: Widget>(wid: &str) -> u64 {
    fulgurite::style::index_of_wid(T::SUB_TABLE, wid).unwrap_or_else(|| panic!("setup: no #{wid}")) as u64 + 1
}

/// A platform's Click on `id`, through the adapter's mapping and the
/// session, then one frame: the routed answer.
fn click(s: &mut Local<RowsApp, Crashing>, id: u64) -> bool {
    let req = ActionRequest { action: Ak::Click, target_tree: TreeId::ROOT, target_node: NodeId(id), data: None };
    let (t, a) = fulgurite::observe::action_of(&req).expect("Click maps to an action");
    let routed = s.a11y_action(t, a);
    s.frame(16.0, 400, 800);
    routed
}

/// **A row's Click presses that row and nothing under it** — R8's showing
/// (R-n-shell-1). Each case runs on a fresh session and asserts its setup
/// from the tree the platform is sent: the row half out of its scroller is
/// in the tree and not hidden, its centre lies outside the scroller and
/// inside `#delete`; the row wholly scrolled away is hidden; the
/// repeater's row 2 centre is inside `#after`; the cover's box holds the
/// first `#under` row's centre.
#[test]
fn a_rows_click_presses_that_row_and_nothing_under_it() {
    let scroll = table_id::<RowsUi>("scroll") - 1;
    let list = scroll + 1;
    let rep = table_id::<RowsUi>("rep");
    let under = table_id::<RowsUi>("under");
    let row = |owner: u64, k: u64| fulgurite::observe::instance_id(owner, k, 0);
    let bounds = |s: &Local<RowsApp, Crashing>, id: u64| node(s, id).and_then(|n| n.bounds()).unwrap_or_else(|| panic!("setup: {id:#x} has no bounds"));
    let centre = |b: fulgurite::observe::accesskit::Rect| ((b.x0 + b.x1) / 2.0, (b.y0 + b.y1) / 2.0);
    let inside = |b: fulgurite::observe::accesskit::Rect, (x, y): (f64, f64)| x >= b.x0 && x < b.x1 && y >= b.y0 && y < b.y1;
    let mut bad = Vec::new();

    // (a) Row 2 of the scroller: half in view, its centre over #delete.
    let mut s = session(rows_app(), rows_sheet(), 400, 800);
    let (r2, clip, del) = (bounds(&s, row(list + 1, 2)), bounds(&s, scroll + 1), bounds(&s, table_id::<RowsUi>("delete")));
    let r2_hidden = node(&s, row(list + 1, 2)).unwrap().is_hidden();
    println!("setup (a): row 2 {r2:?}, hidden {r2_hidden}; scroller {clip:?}; #delete {del:?}; centre {:?}", centre(r2));
    assert!(!r2_hidden && r2.y0 < clip.y1 && r2.y1 > clip.y1, "setup: row 2 is not half out of the scroller");
    assert!(inside(del, centre(r2)), "setup: row 2's centre is not over #delete");
    let routed = click(&mut s, row(list + 1, 2));
    let a = &s.host.app;
    println!("(a) row 2 half in view: routed {routed}, row 2 pressed {} (want 1), #delete pressed {} (want 0), other rows {:?}", a.scroll[2], a.delete, a.scroll);
    if !routed || a.scroll[2] != 1 || a.delete != 0 || a.scroll.iter().sum::<u32>() != 1 {
        bad.push(format!("(a) row 2: routed {routed}, row 2 {} / #delete {}", a.scroll[2], a.delete));
    }

    // (b) Row 3 of the scroller: wholly scrolled away, so hidden, refused.
    let mut s = session(rows_app(), rows_sheet(), 400, 800);
    let r3_hidden = node(&s, row(list + 1, 3)).map(|n| n.is_hidden());
    println!("setup (b): row 3 hidden {r3_hidden:?}");
    assert_eq!(r3_hidden, Some(true), "setup: row 3 is not in the tree hidden");
    let routed = click(&mut s, row(list + 1, 3));
    let a = &s.host.app;
    println!("(b) row 3 hidden: routed {routed} (want false), rows {:?}, #delete {}", a.scroll, a.delete);
    if routed || a.scroll.iter().sum::<u32>() != 0 || a.delete != 0 {
        bad.push(format!("(b) row 3: routed {routed}, rows {:?}, #delete {}", a.scroll, a.delete));
    }

    // (c) The repeater's row 2: half past its box, its centre over #after.
    let mut s = session(rows_app(), rows_sheet(), 400, 800);
    let (q2, aft) = (bounds(&s, row(rep, 2)), bounds(&s, table_id::<RowsUi>("after")));
    println!("setup (c): repeater row 2 {q2:?}; #after {aft:?}");
    assert!(inside(aft, centre(q2)), "setup: the repeater's row 2 centre is not over #after");
    let routed = click(&mut s, row(rep, 2));
    let a = &s.host.app;
    println!("(c) repeater row 2: routed {routed}, row 2 pressed {} (want 1), #after pressed {} (want 0)", a.rep[2], a.after);
    if !routed || a.rep[2] != 1 || a.after != 0 {
        bad.push(format!("(c) repeater row 2: routed {routed}, row 2 {} / #after {}", a.rep[2], a.after));
    }

    // (d) The first #under row, its centre under #cover.
    let mut s = session(rows_app(), rows_sheet(), 400, 800);
    let (u0, cov) = (bounds(&s, row(under, 0)), bounds(&s, table_id::<RowsUi>("cover")));
    println!("setup (d): #under row 0 {u0:?}; #cover {cov:?}");
    assert!(inside(cov, centre(u0)), "setup: #cover does not cover row 0's centre");
    let routed = click(&mut s, row(under, 0));
    let a = &s.host.app;
    println!("(d) covered row 0: routed {routed}, row 0 pressed {} (want 1), #cover pressed {} (want 0)", a.under[0], a.cover);
    if !routed || a.under[0] != 1 || a.cover != 0 {
        bad.push(format!("(d) covered row 0: routed {routed}, row 0 {} / #cover {}", a.under[0], a.cover));
    }

    // (e) The second link of a paragraph: its own `on_link`, with its row.
    let mut s = session(rows_app(), rows_sheet(), 400, 800);
    let doc = table_id::<RowsUi>("doc");
    let l1 = node(&s, row(doc, 1)).map(|n| (n.is_hidden(), n.supports_action(Ak::Click)));
    println!("setup (e): link 1 (hidden, Click) {l1:?}");
    assert_eq!(l1, Some((false, true)), "setup: the second link is not in the tree, shown, with a Click");
    let routed = click(&mut s, row(doc, 1));
    let a = &s.host.app;
    println!("(e) link 1: routed {routed}, links pressed {:?} (want [0, 1])", a.links);
    if !routed || a.links != [0, 1] {
        bad.push(format!("(e) link 1: routed {routed}, links {:?}", a.links));
    }

    // (f) The pass entry's own refusals, below the session's tree check:
    // a row of a disabled list, and one outside an open modal's span, are
    // refused at the host (`pass::activate_row`, as an `Event::Action`).
    let mut s = session(rows_app(), rows_sheet(), 400, 800);
    let enabled = s.host.activate_row(list as u32, 0, 0);
    let mut d = session(rows_app(), rows_sheet(), 400, 800);
    let sheet: &'static [Rule] = Box::leak([rows_sheet(), &[Rule::new(Selector::Id("scroll"), Patch::new().disabled(true))]].concat().into_boxed_slice());
    d.host.set_stylesheet(sheet);
    d.frame(16.0, 400, 800);
    let disabled = d.host.activate_row(list as u32, 0, 0);
    println!("(f) Host::activate_row on row 0: enabled {enabled} (pressed {}), inside a disabled scroller {disabled} (pressed {}, want false, 0)", s.host.app.scroll[0], d.host.app.scroll[0]);
    if !enabled || disabled || d.host.app.scroll[0] != 0 {
        bad.push(format!("(f) enabled {enabled}, disabled {disabled}"));
    }

    assert!(bad.is_empty(), "a row's Click did not land on the row:\n  {}", bad.join("\n  "));
}

// ---- the catalogue gate ---------------------------------------------------

/// Every action `observe` may publish: the domain each node's advertised
/// list is read from.
const ALL: [Ak; 13] = [
    Ak::Click,
    Ak::Focus,
    Ak::Increment,
    Ak::Decrement,
    Ak::SetValue,
    Ak::Expand,
    Ak::Collapse,
    Ak::ShowContextMenu,
    Ak::ScrollDown,
    Ak::ScrollUp,
    Ak::ScrollRight,
    Ak::ScrollLeft,
    Ak::ScrollIntoView,
];

/// One fixture of the gate: a fresh session for each action.
trait Fixture {
    type A: App + 'static;
    const NAME: &'static str;
    const W: u32;
    const H: u32;
    fn session(&self) -> Local<Self::A, Crashing>;
}

struct Catalogue;
impl Fixture for Catalogue {
    type A = catalogue::CatApp;
    const NAME: &'static str = "catalogue";
    const W: u32 = 800;
    const H: u32 = 6000;
    fn session(&self) -> Local<catalogue::CatApp, Crashing> {
        session(catalogue::CatApp { ui: catalogue::build() }, &[], Self::W, Self::H)
    }
}

struct Rows;
impl Fixture for Rows {
    type A = RowsApp;
    const NAME: &'static str = "rows";
    const W: u32 = 400;
    const H: u32 = 800;
    fn session(&self) -> Local<RowsApp, Crashing> {
        session(rows_app(), rows_sheet(), Self::W, Self::H)
    }
}

/// **Every control that can report itself unwired, left unwired** —
/// M99/T99.7, R-n-close-5. The family is the widgets whose `stats` names a
/// handler as `NodeStats::unwired` (`W1014`): `Button`'s `on_click`,
/// `Toggle`'s `on_toggle`, `Video`'s `on_seek` (and its play button's
/// `on_click`), `LinkedMarkdown`'s `on_link` and `Select`'s `on_dismiss`.
/// [`unwired_family_is_the_fixture`] holds the fixture to that list. A
/// control with no handler advertises no action it would then ignore
/// (M92/T92.99's rule, which `Video` and the links missed), so here
/// every advertised action must land as anywhere else.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct UnwiredUi {
    button: Button<UnwiredApp, String>,
    switch: fulgurite_widgets::Switch<UnwiredApp>,
    clip: fulgurite_widgets::Video<UnwiredApp>,
    doc: fulgurite_widgets::LinkedMarkdown<UnwiredApp>,
    select: fulgurite_widgets::Select<UnwiredApp, ()>,
}

#[derive(fulgurite::App, Default)]
struct UnwiredApp {
    #[tree]
    ui: UnwiredUi,
}

/// The kinds [`UnwiredUi`] holds, by the field each reporter names.
const UNWIRED_KINDS: &[&str] = &["on_click", "on_toggle", "on_seek", "on_link", "on_dismiss"];

fn unwired_app() -> UnwiredApp {
    let mut a = UnwiredApp::default();
    a.ui.button.label = "Unwired".into();
    a.ui.switch.set_label("Unwired switch");
    a.ui.clip = fulgurite_widgets::Video::new(fulgurite::ImageId(1), fulgurite::Size { w: 16.0, h: 16.0 });
    a.ui.clip.duration_ms = 65_000;
    a.ui.clip.position_ms = 5_000;
    a.ui.doc = fulgurite_widgets::LinkedMarkdown::linked("see [one](https://a.example)");
    a.ui.select = fulgurite_widgets::Select::new(3, 20.0, |r, i, _| {
        r.label.clear();
        r.label.push_str(["a", "b", "c"][i]);
    });
    a.ui.select.trigger.label = "a".into();
    a
}

struct Unwired;
impl Fixture for Unwired {
    type A = UnwiredApp;
    const NAME: &'static str = "unwired";
    const W: u32 = 400;
    const H: u32 = 800;
    fn session(&self) -> Local<UnwiredApp, Crashing> {
        session(unwired_app(), &[], Self::W, Self::H)
    }
}

/// **The catalogue disabled at its root** — M99/T99.8, R-n-shell-3 (Q6
/// (a)): every node disabled by the root's rule (`Kind("Ui")`). Dispatch
/// refuses every action on a disabled node and below it
/// (`pass::disabled_at`), so the platform must be offered none: the
/// gate's count of advertised actions is bounded at 0 here. A node
/// disabled by its own rule under an enabled parent is `disabled.rs`'s
/// case: disabling every node (`Any`) here could not show it, since each
/// node is then also under a disabled parent (an injection keeping the
/// self-disabled node's actions left that fixture green).
struct DisabledUnder;
impl Fixture for DisabledUnder {
    type A = catalogue::CatApp;
    const NAME: &'static str = "disabled-under";
    const W: u32 = 800;
    const H: u32 = 6000;
    fn session(&self) -> Local<catalogue::CatApp, Crashing> {
        session(catalogue::CatApp { ui: catalogue::build() }, {
            static SHEET: [Rule; 1] = [Rule::new(Selector::Kind("Ui"), Patch::new().disabled(true))];
            &SHEET
        }, Self::W, Self::H)
    }
}

/// **The members found red when the gate was written** (fixture, the
/// nearest author id, the action), each with the finding whose fix closes
/// it. A miss or a refusal not here fails; an entry here that landed fails
/// too, so a fix removes its entries.
const KNOWN: &[(&str, &str, &str, &str)] = &[];

/// What the gate counted over one fixture.
#[derive(Default, Debug)]
struct Tally {
    nodes: usize,
    hidden: usize,
    /// Shown nodes announced disabled.
    disabled: usize,
    undecodable: usize,
    actions: usize,
    landed: usize,
    refused: Vec<String>,
    missed: Vec<String>,
    /// Every (author id, action) that failed, for [`KNOWN`], with why.
    failed: Vec<((String, String), String)>,
    /// Every (author id, action) that landed.
    passed: Vec<(String, String)>,
}

/// Whether `c` records the input landing on `n`: a node of `n`'s subtree
/// that took it (one it appended, or the last that took it, which is how
/// an activation is recorded), or **the composite `n` is a part of** — an
/// ancestor whose own `on_event` took what bubbled from `n` (appended),
/// as a `Toast` decides its ×'s activation. An ancestor's application
/// handler (an activation that bubbled, recorded only as the last taker)
/// is not the node's: that is a press that missed it.
fn took(table: &[fulgurite::desc::NodeDesc], c: &[fulgurite::pass::Consumed], n: usize) -> bool {
    let span = fulgurite::style::subtree_range(table, n);
    let above = |k: usize| {
        let mut j = n;
        while table[j].parent != fulgurite::desc::NO_PARENT {
            j = table[j].parent as usize;
            if j == k {
                return true;
            }
        }
        false
    };
    c.iter().any(|c| {
        c.nodes().iter().any(|&k| span.contains(&(k as usize)) || above(k as usize))
            || c.taker_since(0).is_some_and(|k| span.contains(&(k as usize)))
    })
}

/// What a control has chosen among its items: its text value, its
/// position in its set, its active descendant, and the indices of its
/// selected children.
type Choice = (Option<String>, Option<usize>, Option<u64>, Vec<usize>);

fn choice(n: &AkNode, kids: &[AkNode]) -> Choice {
    (
        n.value().map(str::to_owned),
        n.position_in_set(),
        n.active_descendant().map(|d| d.0),
        kids.iter().enumerate().filter(|(_, k)| k.is_selected() == Some(true)).map(|(i, _)| i).collect(),
    )
}

/// `n`'s children as the tree holds them.
fn kids(tree: &[(u64, AkNode)], n: &AkNode) -> Vec<AkNode> {
    n.children().iter().filter_map(|c| tree.iter().find(|(k, _)| *k == c.0).map(|(_, x)| x.clone())).collect()
}

/// **What landing means, per action** (rule 14) — an exhaustive `match`
/// over core's `ActionKind` (`Action` is `non_exhaustive`; its `kind` is
/// not), so an action added to the framework is decided here before this
/// compiles. `n` is the table node the id names (a row's
/// owner); `before` and `after` the node as the platform was sent it.
#[allow(clippy::too_many_arguments)] // the judge reads both frames whole: a struct would only rename them
fn landed(
    table: &[fulgurite::desc::NodeDesc],
    action: fulgurite::Action,
    n: usize,
    c: &[fulgurite::pass::Consumed],
    focus: Option<u32>,
    before: &AkNode,
    after: Option<&AkNode>,
    before_kids: &[AkNode],
    after_kids: &[AkNode],
) -> Result<(), String> {
    use fulgurite::event::ActionKind as K;
    use fulgurite::Action as A;
    let value = |x: Option<&AkNode>| x.and_then(|x| x.numeric_value());
    match action.kind() {
        K::Default => took(table, c, n).then_some(()).ok_or_else(|| "nothing in the node's subtree took it".into()),
        K::Focus => (focus == Some(n as u32)).then_some(()).ok_or_else(|| format!("focus is {focus:?}")),
        // The number sent; a node that publishes its value as text only
        // (a video's time) shows it moved.
        K::SetValue => match (action, value(Some(before)), value(after)) {
            (A::SetValue(v), _, Some(now)) if (now - v as f64).abs() < 1e-3 => Ok(()),
            (_, None, None) if after.and_then(|x| x.value()) != before.value() => Ok(()),
            (a, _, now) => Err(format!("value {now:?} (text {:?}) after {a:?}", after.and_then(|x| x.value()))),
        },
        // A number moves the way it was asked; a control whose value is a
        // choice among its children (a tab list, a menu bar) moves its
        // choice: the active descendant, or which child is selected.
        K::Increment | K::Decrement => {
            let (b, a) = (value(Some(before)), value(after));
            let moved = match (b, a) {
                (Some(b), Some(a)) if action == A::Increment => a > b,
                (Some(b), Some(a)) => a < b,
                _ => after.is_some_and(|x| choice(x, after_kids) != choice(before, before_kids)),
            };
            moved.then_some(()).ok_or_else(|| format!("value {b:?} -> {a:?}, choice {:?} -> {:?}", choice(before, before_kids), after.map(|x| choice(x, after_kids))))
        }
        // Its own expanded state, or, for a control whose disclosures are
        // its children (a menu bar's titles), one of theirs.
        K::Expand | K::Collapse => {
            let want = action == A::Expand;
            let own = after.and_then(|x| x.is_expanded());
            let kid = after_kids.iter().any(|k| k.is_expanded() == Some(true));
            let ok = own == Some(want) || (own.is_none() && kid == want);
            ok.then_some(()).ok_or_else(|| format!("expanded {own:?} (a child expanded: {kid}), want {want}"))
        }
        K::ContextMenu => took(table, c, n).then_some(()).ok_or_else(|| "nothing in the node's subtree took the request".into()),
        K::ScrollPage => {
            let A::ScrollPage { dx, dy } = action else { unreachable!("a ScrollPage kind") };
            let (axis, b, a) = if dy != 0 {
                ("y", before.scroll_y(), after.and_then(|x| x.scroll_y()))
            } else {
                ("x", before.scroll_x(), after.and_then(|x| x.scroll_x()))
            };
            let sign = if dy != 0 { dy } else { dx };
            match (b, a) {
                (Some(b), Some(a)) if (a - b) * sign as f64 > 0.0 => Ok(()),
                (Some(b), Some(a)) => Err(format!("scroll_{axis} {b} -> {a}")),
                // An offset the node does not publish: who took the page.
                _ if took(table, c, n) => Ok(()),
                _ => Err(format!("scroll_{axis} unpublished and nothing in the subtree took it")),
            }
        }
    }
}

/// The request a platform sends for `a` on `id`, given what the node
/// publishes: a value it is not at, inside its range.
fn request(a: Ak, id: u64, before: &AkNode) -> ActionRequest {
    use fulgurite::observe::accesskit::ActionData;
    let data = (a == Ak::SetValue).then(|| {
        let (v, lo, hi) = (before.numeric_value(), before.min_numeric_value(), before.max_numeric_value());
        let to = match (v, lo, hi) {
            (Some(v), Some(lo), Some(hi)) => if (v - lo).abs() > 1e-6 { lo } else { hi },
            _ => 0.5,
        };
        ActionData::NumericValue(to)
    });
    ActionRequest { action: a, target_tree: TreeId::ROOT, target_node: NodeId(id), data }
}

/// The gate over one fixture: every node of the platform tree that is not
/// hidden, every action it advertises, each on a fresh session.
fn sweep<F: Fixture>(f: &F) -> Tally {
    let table = <<F::A as App>::Tree as Widget>::SUB_TABLE;
    let mut t = Tally::default();
    let first = f.session();
    let nodes: Vec<(u64, AkNode)> = first.a11y_tree().expect("an a11y build has a tree").update.nodes.into_iter().map(|(k, n)| (k.0, n)).collect();
    for (id, n) in &nodes {
        if *id == fulgurite::observe::WINDOW_NODE.0 {
            continue;
        }
        t.nodes += 1;
        let advertised: Vec<Ak> = ALL.iter().copied().filter(|a| n.supports_action(*a)).collect();
        if n.is_hidden() {
            t.hidden += 1;
            continue;
        }
        t.disabled += usize::from(n.is_disabled());
        let owner = if id & (1 << 63) == 0 {
            Some(*id as usize - 1)
        } else {
            fulgurite::observe::instance_of(*id).map(|(o, _, _)| o as usize)
        };
        let Some(owner) = owner else {
            if !advertised.is_empty() {
                t.undecodable += 1;
            }
            continue;
        };
        for a in advertised {
            t.actions += 1;
            let named = |mut k: usize| loop {
                if !table[k].wid.is_empty() || table[k].parent == fulgurite::desc::NO_PARENT {
                    break table[k].wid;
                }
                k = table[k].parent as usize;
            };
            let what = format!("{}: {:?} {id:#x} (in #{}) {a:?}", F::NAME, n.role(), named(owner));
            let key = (named(owner).to_string(), format!("{a:?}"));
            let mut s = f.session();
            let req = request(a, *id, n);
            let Some((target, action)) = fulgurite::observe::action_of(&req) else {
                t.refused.push(format!("{what}: the window maps it to nothing"));
                t.failed.push((key, format!("refused: {what}: the window maps it to nothing")));
                continue;
            };
            let _ = s.host.take_consumed();
            let routed = s.a11y_action(target, action);
            let c1 = s.host.take_consumed();
            s.frame(16.0, F::W, F::H);
            let c2 = s.host.take_consumed();
            s.frame(16.0, F::W, F::H);
            if !routed {
                t.failed.push((key, format!("refused: {what}")));
                t.refused.push(what);
                continue;
            }
            let now: Vec<(u64, AkNode)> = s.a11y_tree().expect("a tree").update.nodes.into_iter().map(|(k, n)| (k.0, n)).collect();
            let after = now.iter().find(|(k, _)| k == id).map(|(_, n)| n.clone());
            let (bk, ak) = (kids(&nodes, n), after.as_ref().map(|a| kids(&now, a)).unwrap_or_default());
            match landed(table, action, owner, &[c1, c2], s.host.input.focus, n, after.as_ref(), &bk, &ak) {
                Ok(()) => {
                    t.landed += 1;
                    t.passed.push(key);
                }
                Err(why) => {
                    t.failed.push((key, format!("missed: {what}: {why}")));
                    t.missed.push(format!("{what}: {why}"));
                }
            }
        }
    }
    t
}

/// **Every action the platform tree advertises lands on its node** — the
/// family gate (R8 §3 E). Over the catalogue and the row fixture: for each
/// node of `Session::a11y_tree` that is not hidden and each action it
/// advertises (the reporter's list is the input), the action is sent
/// through the adapter's mapping and `Session::a11y_action` on a fresh
/// session and judged by [`landed`] (the dispatch observable is the
/// oracle). A refused advertised action fails as a miss does. Printed:
/// nodes, hidden (not in the domain), undecodable ids (bound 0 here: the
/// catalogue nests no arena), actions, landed, refused, missed; the floor
/// is the catalogue's own count of advertised actions and the fixture's
/// row Clicks.
#[test]
fn every_advertised_action_lands_on_its_node() {
    let (cat, rows, unwired) = (sweep(&Catalogue), sweep(&Rows), sweep(&Unwired));
    let off_under = sweep(&DisabledUnder);
    let mut bad = Vec::new();
    {
        let (name, t) = ("disabled-under", &off_under);
        println!("{name}: nodes {}, disabled {} (bound {}), actions advertised {} (bound 0)", t.nodes, t.disabled, t.nodes - t.hidden, t.actions);
        if t.disabled < t.nodes - t.hidden {
            bad.push(format!("setup: {name}: {} of {} shown nodes are disabled", t.disabled, t.nodes - t.hidden));
        }
        if t.actions > 0 {
            bad.push(format!("{name}: {} action(s) advertised on disabled nodes", t.actions));
        }
    }
    for (name, t) in [("catalogue", &cat), ("rows", &rows), ("unwired", &unwired), ("disabled-under", &off_under)] {
        println!(
            "{name}: nodes {}, hidden {} (not in the domain), undecodable {} (bound 0), actions {}, landed {}, refused {} (bound 0), missed {} (bound 0)",
            t.nodes,
            t.hidden,
            t.undecodable,
            t.actions,
            t.landed,
            t.refused.len(),
            t.missed.len()
        );
        for r in &t.refused {
            println!("  refused: {r}");
        }
        for m in &t.missed {
            println!("  missed: {m}");
        }
        let known = |k: &(String, String)| KNOWN.iter().any(|e| e.0 == name && e.1 == k.0 && e.2 == k.1);
        for (k, r) in &t.failed {
            if !known(k) {
                bad.push(r.clone());
            }
        }
        for e in KNOWN.iter().filter(|e| e.0 == name) {
            if t.passed.iter().any(|k| k.0 == e.1 && k.1 == e.2) {
                bad.push(format!("stale KNOWN entry: {e:?} landed"));
            } else if !t.failed.iter().any(|(k, _)| k.0 == e.1 && k.1 == e.2) {
                bad.push(format!("KNOWN entry names no advertised action: {e:?}"));
            }
        }
        if t.undecodable != 0 {
            bad.push(format!("{name}: {} undecodable id(s) advertise an action", t.undecodable));
        }
    }
    assert!(cat.actions >= 40, "setup: the catalogue advertised only {} actions", cat.actions);
    assert!(rows.actions >= 10, "setup: the row fixture advertised only {} actions", rows.actions);
    assert!(bad.is_empty(), "{} advertised action(s) did not land:\n  {}", bad.len(), bad.join("\n  "));
}

/// **The agent's `input.invokeAction` on a row is the row's activation
/// too** — R-n-shell-1's sibling (M99/T99.7). The method pressed the row's
/// centre for any id without a table index, as the window did, so the
/// same row 2 pressed `#delete`. Through the window's own agent route
/// (`Session::agent`, `Live`): row 2 half in view presses itself, and row
/// 3, scrolled away, is refused by name.
#[cfg(feature = "agent")]
#[test]
fn the_agents_row_action_presses_that_row() {
    use fulgurite_shell::session::{FrameSource, Screen};
    struct Blind;
    impl Screen for Blind {
        fn present(&mut self, _src: &mut dyn FrameSource, _page: Color) -> fulgurite_shell::session::FrameTimes {
            Default::default()
        }
        fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
            None
        }
        fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
            None
        }
    }
    let mut s = session(rows_app(), rows_sheet(), 400, 800);
    let call = |s: &mut Local<RowsApp, Crashing>, sel: &str| -> serde_json::Value {
        let req = serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "input.invokeAction", "params": {"selector": sel}}).to_string();
        serde_json::from_str(&s.agent(&req, &mut Blind)).expect("the reply is JSON")
    };
    let r2 = call(&mut s, "#scroll > %2");
    let a = &s.host.app;
    println!("agent, #scroll > %2: reply {r2}; row 2 pressed {} (want 1), #delete {} (want 0)", a.scroll[2], a.delete);
    let r3 = call(&mut s, "#scroll > %3");
    println!("agent, #scroll > %3 (scrolled away): reply {r3}");
    let a = &s.host.app;
    assert!(r2.get("error").is_none() && a.scroll[2] == 1 && a.delete == 0, "the agent's row action did not press row 2: {r2}");
    assert!(r3.get("error").is_some() && a.scroll[3] == 0, "the agent acted on a row scrolled away: {r3}");
}

/// **The unwired fixture is what it says** (M99/T99.7, R-n-close-5): each
/// of [`UnwiredUi`]'s controls is asked through `stats`, and the handlers
/// they name as `NodeStats::unwired` must be [`UNWIRED_KINDS`], so a
/// control wired by a default, or a reporter renamed, shows here. The list
/// itself is the five `out.unwired` sites in `fulgurite-widgets`, read by
/// hand: a new reporter is not found by this test.
#[cfg(feature = "agent")]
#[test]
fn unwired_family_is_the_fixture() {
    use fulgurite::desc::NodeStats;
    use fulgurite::Node;
    let a = unwired_app();
    let mut names: Vec<&str> = Vec::new();
    let ui = &a.ui;
    let nodes: [&dyn Node; 5] = [&ui.button, &ui.switch, &ui.clip, &ui.doc, &ui.select];
    for n in nodes {
        let mut out = NodeStats::default();
        n.stats(&mut out);
        names.extend(out.unwired);
    }
    names.sort_unstable();
    let mut want = UNWIRED_KINDS.to_vec();
    want.sort_unstable();
    println!("unwired reporters in the fixture: {names:?} (want {want:?})");
    assert_eq!(names, want, "the unwired fixture does not hold one control per unwired reporter");
}

// ---- the state sweep (M100/T100.5) ----------------------------------------

/// Send `a` (with `data`) to `id` through the adapter's mapping, then two
/// frames: the routed answer.
fn send<A: App + 'static>(s: &mut Local<A, Crashing>, id: u64, a: Ak, data: Option<f64>, w: u32, h: u32) -> bool {
    use fulgurite::observe::accesskit::ActionData;
    let req = ActionRequest { action: a, target_tree: TreeId::ROOT, target_node: NodeId(id), data: data.map(ActionData::NumericValue) };
    let Some((t, act)) = fulgurite::observe::action_of(&req) else { return false };
    let routed = s.a11y_action(t, act);
    s.frame(16.0, w, h);
    s.frame(16.0, w, h);
    routed
}

/// A key pressed and released at the focus, then two frames.
fn press<A: App + 'static>(s: &mut Local<A, Crashing>, k: fulgurite::Key, w: u32, h: u32) {
    s.host.post(fulgurite::Event::Key { key: k, down: true });
    s.host.post(fulgurite::Event::Key { key: k, down: false });
    s.frame(16.0, w, h);
    s.frame(16.0, w, h);
}

/// The two values a range publishes as text, `"lo..hi"`.
fn two_values(n: &AkNode) -> Option<(f64, f64)> {
    let (a, b) = n.value()?.split_once("..")?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

/// What a node publishes as its value: the number and the text.
fn published(n: &AkNode) -> (Option<f64>, Option<String>) {
    (n.numeric_value(), n.value().map(str::to_owned))
}

/// The states a stepping control is driven to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Min,
    Max,
    Collapsed,
}

/// A fresh session with `id` focused and driven to `state` through the
/// node's own actions: `SetValue` to the bound, and where the value the
/// node publishes is not there yet (a range moves its active handle), a
/// step toward it and `SetValue` again. `None` when the state was not
/// reached, with what was read.
fn driven<F: Fixture>(f: &F, id: u64, state: State) -> Result<Local<F::A, Crashing>, String> {
    let mut s = f.session();
    send(&mut s, id, Ak::Focus, None, F::W, F::H);
    let read = |s: &Local<F::A, Crashing>| node(s, id).ok_or_else(|| format!("{id:#x} left the tree"));
    let n = read(&s)?;
    let (lo, hi) = (n.min_numeric_value().unwrap_or(0.0), n.max_numeric_value().unwrap_or(1.0));
    match state {
        State::Min | State::Max => {
            let (to, step) = if state == State::Min { (lo, Ak::Decrement) } else { (hi, Ak::Increment) };
            for _ in 0..4 {
                send(&mut s, id, Ak::SetValue, Some(to), F::W, F::H);
                let n = read(&s)?;
                if n.numeric_value().is_some_and(|v| (v - to).abs() < 1e-6) {
                    return Ok(s);
                }
                if !n.supports_action(step) {
                    return Err(format!("at {:?}, short of {to}, and {step:?} not advertised", published(&n)));
                }
                send(&mut s, id, step, None, F::W, F::H);
            }
            Err(format!("{:?} after four tries toward {to}", published(&read(&s)?)))
        }
        State::Collapsed => {
            let Some((a, b)) = two_values(&n) else { return Err("one value".into()) };
            let other = if n.numeric_value().is_some_and(|v| (v - a).abs() < 1e-6) { b } else { a };
            send(&mut s, id, Ak::SetValue, Some(other), F::W, F::H);
            let n = read(&s)?;
            match two_values(&n) {
                Some((a, b)) if (a - b).abs() < 1e-6 => Ok(s),
                v => Err(format!("not collapsed: {v:?}")),
            }
        }
    }
}

/// **The members found red when the state sweep was written** (the node's
/// label, the state, what failed), each with the finding that closes it.
/// A failure not here fails; an entry here that passes fails too.
const STATE_KNOWN: &[(&str, &str)] = &[
    ("Volume Min advertised Decrement", "R-o-close-3"),
    ("Volume Min landed Decrement", "R-o-close-3"),
    ("Volume Max advertised Increment", "R-o-close-3"),
    ("Volume Max landed Increment", "R-o-close-3"),
    ("Quantity Min advertised Decrement", "R-o-close-4"),
    ("Quantity Min landed Decrement", "R-o-close-4"),
    ("Quantity Max advertised Increment", "R-o-close-4"),
    ("Quantity Max landed Increment", "R-o-close-4"),
    ("Price Min advertised Decrement", "R-o-close-5"),
    ("Price Min landed Decrement", "R-o-close-5"),
    ("Price Max advertised Increment", "R-o-close-5"),
    ("Price Max landed Increment", "R-o-close-5"),
    ("Sidebar Min advertised Decrement", "R-o-close-6"),
    ("Sidebar Min landed Decrement", "R-o-close-6"),
    ("Sidebar Max advertised Increment", "R-o-close-6"),
    ("Sidebar Max landed Increment", "R-o-close-6"),
    ("Workspace Min advertised Decrement", "R-o-close-7"),
    ("Workspace Min landed Decrement", "R-o-close-7"),
    ("Workspace Max advertised Increment", "R-o-close-7"),
    ("Workspace Max landed Increment", "R-o-close-7"),
];

/// **Every stepping action lands in every state** — M100/T100.5 (the
/// family of R-o-widgets-other-3). T99.7's gate ran on the catalogue as
/// booted, where no range is collapsed and no control is at an end. Here
/// every node of the catalogue that advertises `Increment` or `Decrement`
/// and publishes a numeric value with its bounds (the domain, printed) is
/// driven, on a fresh session, to its minimum, its maximum and, where it
/// publishes two values, collapsed (the states reached are printed, floor:
/// the `RangeSlider` collapsed). In each state:
///
/// - **it advertises what dispatch does** (M99's Q6 (a), decided in the
///   task): at its maximum no `Increment`, at its minimum no `Decrement`;
/// - **every stepping action it advertises lands**: the value it
///   publishes moves the way the action names (rule 14: `handled` alone is
///   not landing);
/// - **the keyboard does what the action does**: Up and, on a slider, Right
///   publish what `Increment` publishes; Down and Left what `Decrement`
///   does. A text field's Left and Right move its caret, so a field is held
///   to Up and Down only.
#[test]
fn every_advertised_action_lands_in_every_state() {
    use fulgurite::Key;
    use fulgurite::observe::accesskit::Role;
    let f = Catalogue;
    let first = f.session();
    let nodes: Vec<(u64, AkNode)> = first.a11y_tree().expect("a tree").update.nodes.into_iter().map(|(k, n)| (k.0, n)).collect();
    let mut bad: Vec<(String, String)> = Vec::new();
    let mut domain = Vec::new();
    let mut unjudged = Vec::new();
    let (mut reached, mut checked) = (Vec::new(), 0usize);
    for (id, n) in &nodes {
        let steps = n.supports_action(Ak::Increment) || n.supports_action(Ak::Decrement);
        if !steps || n.is_hidden() || n.numeric_value().is_none() || n.min_numeric_value().is_none() || n.max_numeric_value().is_none() {
            continue;
        }
        let label = n.label().unwrap_or_default().to_string();
        let name = format!("{:?} {id:#x} {label:?}", n.role());
        domain.push(name.clone());
        let states: &[State] = if two_values(n).is_some() { &[State::Min, State::Max, State::Collapsed] } else { &[State::Min, State::Max] };
        for &state in states {
            let s = match driven(&f, *id, state) {
                Ok(s) => s,
                Err(why) => {
                    bad.push((format!("{label} {state:?} reach"), format!("{name}: could not reach {state:?}: {why}")));
                    continue;
                }
            };
            let at = node(&s, *id).expect("the node is in the tree");
            reached.push(format!("{name} {state:?} {:?}", published(&at)));
            let (v, lo, hi) = (at.numeric_value().unwrap(), at.min_numeric_value().unwrap(), at.max_numeric_value().unwrap());
            if (v - hi).abs() < 1e-6 && at.supports_action(Ak::Increment) {
                bad.push((format!("{label} {state:?} advertised Increment"), format!("{name} {state:?}: advertises Increment at its maximum {v}")));
            }
            if (v - lo).abs() < 1e-6 && at.supports_action(Ak::Decrement) {
                bad.push((format!("{label} {state:?} advertised Decrement"), format!("{name} {state:?}: advertises Decrement at its minimum {v}")));
            }
            for (a, up, keys) in [
                (Ak::Increment, true, [Key::Up, Key::Right]),
                (Ak::Decrement, false, [Key::Down, Key::Left]),
            ] {
                if !at.supports_action(a) {
                    continue;
                }
                checked += 1;
                let mut s = driven(&f, *id, state).expect("reached once");
                send(&mut s, *id, a, None, Catalogue::W, Catalogue::H);
                let after = node(&s, *id).expect("the node is in the tree");
                let now = after.numeric_value();
                let moved = match now {
                    Some(now) if up => now > v,
                    Some(now) => now < v,
                    None => false,
                };
                println!("  {name} {state:?} {a:?}: {:?} -> {:?}", published(&at), published(&after));
                if !moved {
                    bad.push((format!("{label} {state:?} landed {a:?}"), format!("{name} {state:?}: {a:?} did not land: {:?} -> {:?}", published(&at), published(&after))));
                }
                // The keys a role steps by: a slider both axes, a spin
                // button's field Up and Down; a splitter's axis is its
                // orientation, which none publishes, so it is printed as
                // not judged rather than guessed.
                let keys: &[Key] = match at.role() {
                    Role::Slider => &keys,
                    Role::SpinButton => &keys[..1],
                    _ => {
                        unjudged.push(format!("{name} {a:?}"));
                        &[]
                    }
                };
                for &k in keys {
                    let mut s = driven(&f, *id, state).expect("reached once");
                    press(&mut s, k, Catalogue::W, Catalogue::H);
                    let by_key = node(&s, *id).expect("the node is in the tree");
                    if published(&by_key) != published(&after) {
                        bad.push((format!("{label} {state:?} key {k:?}"), format!("{name} {state:?}: {k:?} published {:?}, {a:?} {:?}", published(&by_key), published(&after))));
                    }
                }
            }
        }
    }
    println!("domain ({}): {domain:?}", domain.len());
    for r in &reached {
        println!("reached: {r}");
    }
    println!("keys not judged (no orientation published): {unjudged:?}");
    println!("stepping actions judged: {checked}; failures: {}", bad.len());
    assert!(reached.iter().any(|r| r.contains("Collapsed") && r.contains("Slider")), "setup: no range was collapsed");
    assert!(domain.len() >= 3, "setup: only {} stepping node(s) in the domain", domain.len());
    let mut fail = Vec::new();
    for (key, msg) in &bad {
        match STATE_KNOWN.iter().find(|k| k.0 == key) {
            Some(k) => println!("  known ({}): {msg}", k.1),
            None => fail.push(msg.clone()),
        }
    }
    for k in STATE_KNOWN {
        if !bad.iter().any(|b| b.0 == k.0) {
            fail.push(format!("stale STATE_KNOWN entry: {k:?} passes"));
        }
    }
    assert!(fail.is_empty(), "{} failure(s):\n  {}", fail.len(), fail.join("\n  "));
}
