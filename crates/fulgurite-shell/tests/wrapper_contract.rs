//! **Every hand-written container keeps the two wrapper contracts** —
//! M96/T96.2 (`docs/plan-review-fixes-c2108d4e.md`, R-j-text-1,
//! R-j-widgets-1), over a family found, not listed (M98/T98.9).
//!
//! - **Own size** (M57/B26): a wrapper lays its children out inside its
//!   own box, not across what it was offered. Each type is put at
//!   `Fixed(200)` in a 400 px column and every in-flow node of its
//!   subtree must end inside it (a node under a `Popup`, which floats its
//!   content, is out of flow and not asked). A `Fixed(220)` `SearchField`
//!   once laid its field out 148 px past its own edge; R5 found
//!   `RichTextEditor` and `Labelled` doing it after three sweeps.
//! - **A leaf's parts are its text runs** (M100/T100.2,
//!   R-o-widgets-text-2): a one-node case passed whatever its spans did,
//!   so a `RichText` wrapping at its offer painted 194 px past a 100 px
//!   box with this gate green. Every text run a leaf paints, as its
//!   command's ink before any clip, must lie inside its content box
//!   (`leaf_size`); a single-line field, which never wraps, keeps its one
//!   run under a clip inside its box instead (`field_size`). Each leaf
//!   case shows its text can overflow: the text, measured unwrapped by the
//!   host's measurer, is wider than the box, printed. Which leaves paint
//!   text is found from the catalogue
//!   (`fulgurite-widgets/tests/a11y_roles.rs`,
//!   `every_catalogue_text_leaf_has_an_own_size_case`). **What it cannot
//!   see**: a leaf's own cluster layout, which only a face produces and
//!   which carets and hits read, since the renderer re-wraps each run in
//!   its rect; `TextArea`'s is held by `ime_area.rs`'s
//!   `a_fixed_width_area_wraps_at_its_own_width`.
//! - **Handler forwarding**: a probe button in every slot a caller fills,
//!   pressed at its centre, runs its handler. `PaneGrid` routed none, so a
//!   control in any of its panes was hit and pressed and never ran.
//! - **Flow presence** (M104/T104.0, GitHub #6, #7, #10): every slot a
//!   caller fills is given a `None`, the wrapper is styled a padded fixed
//!   box, and it must answer `Node::in_flow` as the box it is left with
//!   says: no area, not in its
//!   parent's flow (or a spaced row keeps a gap for it and a column a fill
//!   share); an area, in it. `in_flow` is provided `true`, which is wrong
//!   for a wrapper that is laid out as exactly what it holds, and this is
//!   what finds one that does not forward. Every `forwards:` case has a
//!   `presence:` case, read from this file.
//!
//! **The family is not written here.** Which widgets are containers is
//! answered by the program: every catalogue row whose node owns another
//! row of its table or an arena must have an `own-size: <Type>` case below
//! (`fulgurite-widgets/tests/a11y_roles.rs`,
//! `every_catalogue_container_has_an_own_size_case`). Core's hand-written
//! `impl Node`s (`List`, `Dyn`, `Repeat`, `Either`, `Option`) are containers
//! unless listed with a reason, and every type whose self takes a type
//! parameter bound by `Widget` needs a `forwards: <Type>` case: both held by
//! the parsed source index (`tools/source-index/tests/containers.rs`, `just
//! scans`). Until M98/T98.9 a script counted a type as a container when its
//! `layout` matched `<binding>.layout(`, and a UFCS call passed it
//! (R-m-gates-7). Each case's setup is asserted: the wrapper is 200 wide,
//! something in it was laid out, and each probe is laid out and is what a
//! press at its centre lands on.

use fulgurite::event::{App, EventCtx};
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::widget::Node;
use fulgurite::{App as DeriveApp, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::ops::Spacer;

const WINDOW: (u32, u32) = (400, 900);

const FILE: [fulgurite::menu::MenuEntry; 2] = [fulgurite::menu::MenuEntry::new("New", 1), fulgurite::menu::MenuEntry::new("Save", 2)];
const MENU: [fulgurite::menu::MenuSection; 1] = [fulgurite::menu::MenuSection { title: "File", entries: &FILE }];
const BOX_W: f32 = 200.0;

/// Every in-flow node of the subtree at `w`, `w` excluded: a `Popup`,
/// which floats its content, and everything under it are out of flow.
fn in_flow<A: App>(h: &Host<A>, w: usize) -> Vec<usize> {
    let table = <A::Tree as Widget>::SUB_TABLE;
    let floats = |k: usize| {
        // Out of flow when an ancestor up to and including `w` floats it.
        let mut i = k;
        while i != w {
            i = table[i].parent as usize;
            if h.app.tree().node(i).floats_children() {
                return true;
            }
        }
        false
    };
    // A floating node itself occupies no box in flow either.
    fulgurite::style::subtree_range(table, w)
        .skip(1)
        .filter(|&k| !floats(k) && !h.app.tree().node(k).floats_children())
        .collect()
}

/// Lay `app` out with `#w` at `Fixed(200)` and answer the overflow.
fn own_size<A: App>(name: &str, app: A) -> Vec<(usize, f32)> {
    own_size_rows(name, app, |_| Vec::new())
}

/// [`own_size`] for a container whose content is an arena (core's `List`,
/// `Dyn`, `Repeat`), which the main table does not hold: `rows` answers
/// each materialized row root's state, and each is judged as an in-flow
/// node is (its row number stands for the node index).
fn own_size_rows<A: App>(name: &str, app: A, rows: fn(&A) -> Vec<fulgurite::NodeState>) -> Vec<(usize, f32)> {
    own_size_in(name, app, rows, None)
}

/// The text runs node `w` paints itself, each as the ink of its command
/// before any clip (`display::cmd_ink`, M99/T99.3): a leaf's clip would
/// hide the very overflow asked about. Beside each, the clip it was
/// painted under (the open clips intersected), if any.
fn text_runs<A: App>(h: &Host<A>, w: usize) -> Vec<(fulgurite::display::Rect, Option<fulgurite::display::Rect>)> {
    use fulgurite::display::Cmd;
    let mut list = fulgurite::display::DisplayList::new();
    h.app.tree().node(w).paint(&h.states, w, &mut list);
    let mut clips: Vec<fulgurite::display::Rect> = Vec::new();
    let mut out = Vec::new();
    for c in &list.cmds {
        match c {
            Cmd::PushClip { rect, .. } => {
                let r = clips.last().map_or(*rect, |o| [o[0].max(rect[0]), o[1].max(rect[1]), o[2].min(rect[2]), o[3].min(rect[3])]);
                clips.push(r);
            }
            Cmd::PopClip => {
                clips.pop();
            }
            Cmd::Text { .. } => out.extend(fulgurite::display::cmd_ink(c).map(|r| (r, clips.last().copied()))),
            _ => {}
        }
    }
    out
}

/// How a text leaf keeps its text in its box.
#[derive(Clone, Copy, PartialEq)]
enum Fit {
    /// It wraps or cuts its text to its content box: every run inside it.
    Wraps,
    /// **A single-line field scrolls one run under its own clip** (B7: a
    /// field never wraps; its run's rect holds the whole run, and the clip
    /// alone decides what shows, `input.rs`): one run, painted under a
    /// clip that lies inside the node's box.
    Scrolls,
}

/// [`own_size`] for a **leaf that emits text** — M100/T100.2: `text` is
/// what the case gave it, measured unwrapped at the leaf's own font size
/// by the measurer the host lays out with (the block stand-in), and that
/// width must exceed [`BOX_W`] (rule 26: a text that fits proves nothing
/// about a leaf's box), printed beside it.
fn leaf_size<A: App>(name: &str, text: &str, app: A) -> Vec<(usize, f32)> {
    own_size_in(name, app, |_| Vec::new(), Some((text, Fit::Wraps)))
}

/// [`leaf_size`] for a single-line field ([`Fit::Scrolls`]).
fn field_size<A: App>(name: &str, text: &str, app: A) -> Vec<(usize, f32)> {
    own_size_in(name, app, |_| Vec::new(), Some((text, Fit::Scrolls)))
}

fn own_size_in<A: App>(name: &str, app: A, rows: fn(&A) -> Vec<fulgurite::NodeState>, text: Option<(&str, Fit)>) -> Vec<(usize, f32)> {
    let mut h: Host<A> = Host::new(app, WINDOW.0, WINDOW.1);
    h.set_stylesheet(&[Rule::new(Selector::Id("w"), Patch::new().width(Length::Fixed(BOX_W)))]);
    h.pump();
    h.pump();
    let table = <A::Tree as Widget>::SUB_TABLE;
    let w = fulgurite::style::index_of_wid(table, "w").expect("#w");
    // A wrapper whose seed does not read `width` is its content's box
    // (`Tooltip`, M94/T94.12): it cannot be given a box narrower than its
    // offer, so it is asked against the box it took.
    let styled = <A::Tree as Widget>::SEEDS[w].reads.contains(fulgurite::style::Fields::WIDTH);
    if styled {
        assert_eq!(h.states[w].size.w, BOX_W, "{name}: setup: the wrapper is not Fixed({BOX_W})");
    }
    // A composite whose parts are not nodes (`NumberInput` lays its field
    // out into its own slot), or whose every part floats (`MenuBar`'s menu,
    // `Popup`'s content), has nothing in flow that could end past its edge.
    let flow = in_flow(&h, w);
    let arena = rows(&h.app);
    if !arena.is_empty() {
        let edge = h.states[w].pos.x + h.states[w].size.w;
        let laid: Vec<_> = arena.iter().filter(|s| s.size.w > 0.0 && s.size.h > 0.0).collect();
        assert!(!laid.is_empty(), "{name}: setup: no row of the arena was laid out");
        let over: Vec<(usize, f32)> =
            laid.iter().enumerate().map(|(k, s)| (k, s.pos.x + s.size.w)).filter(|&(_, end)| end > edge + 0.5).collect();
        println!("{name:16} {:>5.1} wide, {:>3} arena rows laid out inside, {} past its edge {:?}", h.states[w].size.w, laid.len(), over.len(), over);
        return over;
    }
    if flow.is_empty() && fulgurite::style::subtree_range(table, w).len() == 1 {
        // **A leaf's parts are its text runs** (M100/T100.2,
        // R-o-widgets-text-2): this branch passed a leaf whatever its
        // spans did, so a `RichText` wrapping at its offer painted 194 px
        // past a 100 px box with the gate green. Every run it paints must
        // lie inside its content box.
        let runs = text_runs(&h, w);
        if !runs.is_empty() {
            let (text, fit) = text.unwrap_or_else(|| panic!("{name}: setup: a leaf that paints text; its case must be `leaf_size`, which shows its text can overflow"));
            let natural = fulgurite::cx::TextMeasure::measure(&mut fulgurite::cx::BlockMetrics, text, h.styles[w].font_size, 0.0).w;
            assert!(natural > BOX_W, "{name}: setup: its text is {natural:.1} wide unwrapped, which fits {BOX_W}, so it cannot show an overflow");
            let (s, pad) = (h.states[w], h.styles[w].padding);
            let (left, right) = (s.pos.x + pad.left, s.pos.x + s.size.w - pad.right);
            let boxed = |c: &fulgurite::display::Rect| c[0] >= s.pos.x - 0.5 && c[2] <= s.pos.x + s.size.w + 0.5;
            let over: Vec<(usize, f32)> = runs
                .iter()
                .enumerate()
                .filter(|(_, (r, clip))| {
                    let past = r[0] < left - 0.5 || r[2] > right + 0.5;
                    past && !(fit == Fit::Scrolls && runs.len() == 1 && clip.is_some_and(|c| boxed(&c)))
                })
                .map(|(k, (r, _))| (k, r[2]))
                .collect();
            let how = if fit == Fit::Scrolls { "a field, one run under its own clip" } else { "a leaf" };
            println!(
                "{name:16} {:>5.1} wide, {how}: {} text run(s), unwrapped {natural:.1} (> {BOX_W}), content {left:.1}..{right:.1}, clips {:?}, {} past it {over:?}",
                s.size.w,
                runs.len(),
                runs.iter().map(|r| r.1).collect::<Vec<_>>(),
                over.len()
            );
            return over;
        }
    }
    if flow.is_empty() {
        let n = fulgurite::style::subtree_range(table, w).len() - 1;
        let why = if n == 0 { "one node, its parts are not nodes".to_string() } else { format!("{n} parts, all floating") };
        println!("{name:16} {:>5.1} wide, nothing in flow ({why})", h.states[w].size.w);
        return Vec::new();
    }
    let laid = flow.iter().filter(|&&k| h.states[k].size.w > 0.0 && h.states[k].size.h > 0.0).count();
    assert!(laid > 0, "{name}: setup: nothing inside the wrapper was laid out");
    let edge = h.states[w].pos.x + h.states[w].size.w;
    let over: Vec<(usize, f32)> = flow
        .into_iter()
        .filter(|&k| h.states[k].size.w > 0.0 && h.states[k].size.h > 0.0)
        .map(|k| (k, h.states[k].pos.x + h.states[k].size.w))
        .filter(|&(_, end)| end > edge + 0.5)
        .collect();
    let note = if styled { "" } else { " (width not styleable)" };
    println!("{name:16} {:>5.1} wide{note}, {laid:>3} nodes laid out inside, {} past its edge {:?}", h.states[w].size.w, over.len(), over);
    over
}

/// Press every probe button at its centre and answer the ones whose
/// handler did not run. `hits` reads the nodes the handler recorded.
fn forwards<A: App>(name: &str, app: A, hits: fn(&A) -> &[u32]) -> Vec<u32> {
    let mut h: Host<A> = Host::new(app, WINDOW.0, WINDOW.1);
    // Each probe at its own size: a filling probe in `AppBar`'s leading
    // slot spans the bar and takes the press meant for the actions'.
    h.set_stylesheet(&[Rule::new(Selector::Class("probe-box"), Patch::new().width(Length::Shrink))]);
    h.pump();
    h.pump();
    let table = <A::Tree as Widget>::SUB_TABLE;
    let probes: Vec<usize> = (0..table.len()).filter(|&k| table[k].wid == "probe").collect();
    assert!(!probes.is_empty(), "{name}: setup: no probe in the tree");
    let mut dead = Vec::new();
    for &b in &probes {
        let s = h.states[b];
        assert!(s.size.w > 0.0 && s.size.h > 0.0, "{name}: setup: probe {b} was not laid out ({:?})", s.size);
        let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
        let at = h.hit_at(x, y).map(|t| t.node);
        assert_eq!(at, Some(b as u32), "{name}: setup: a press at probe {b}'s centre lands on {at:?}");
        let before = hits(&h.app).len();
        h.click(x, y);
        h.pump();
        h.pump();
        let ran = hits(&h.app)[before..].contains(&(b as u32));
        if !ran {
            dead.push(b as u32);
        }
    }
    println!("{name:16} {} probes pressed, {} handlers did not run {dead:?}", probes.len(), dead.len());
    dead
}

/// One tree per wrapper: `#w` holding the wrapper, and a probe button
/// type whose handler records the node it ran for.
macro_rules! tree {
    ($m:ident, $ty:ty) => {
        mod $m {
            #![allow(dead_code, unused_imports)]
            use super::*;

            #[derive(StaticTree, Default)]
            #[widget(column, spacing = 0.0)]
            #[widget_class("probe-box")]
            pub struct Probe {
                #[widget_id("probe")]
                pub b: Button<App>,
            }

            pub fn probe() -> Probe {
                let mut p = Probe::default();
                p.b.label = "probe";
                p.b.on_click = Some(|a: &mut App, cx: &EventCtx| a.hits.push(cx.target));
                p
            }

            #[derive(StaticTree, Default)]
            #[widget(column, spacing = 0.0)]
            pub struct Ui {
                #[widget_id("w")]
                pub w: $ty,
                pub after: Spacer,
            }

            #[derive(DeriveApp, Default)]
            pub struct App {
                #[tree]
                pub ui: Ui,
                pub hits: Vec<u32>,
            }

            pub fn with(w: $ty) -> App {
                App { ui: Ui { w, after: Spacer::default() }, hits: Vec::new() }
            }

            pub fn hits(a: &App) -> &[u32] {
                &a.hits
            }

            /// The wrapper's own answer, asked of the field, not of
            /// `node(w)`: an `Option` delegates `node` to what it holds.
            pub fn in_flow(a: &App) -> bool {
                fulgurite::widget::Node::in_flow(&a.ui.w)
            }
        }
    };
}

// ---- the slotted wrappers: own size, and forwarding --------------------

tree!(card, Card<Probe>);
tree!(glass, Glass<Probe>);
tree!(labelled, Labelled<Probe>);
tree!(pin, Pin<Probe>);
tree!(pop, Pop<App, Probe>);
tree!(tooltip, Tooltip<Probe>);
tree!(context_menu, ContextMenu<Probe>);
tree!(scroll_view, ScrollView<Probe>);
tree!(veil, Modal<Probe>);
tree!(app_bar, AppBar<&'static str, Probe, Probe>);
tree!(pull, PullToRefresh<Probe>);
tree!(split_pane, SplitPane<Probe, Probe>);
tree!(collapsible, Collapsible<Probe>);
tree!(pane_grid, PaneGrid<Probe, Probe, Probe, Probe>);
tree!(popup, Popup<Probe>);
tree!(data_grid, DataGrid<Probe, (), 2>);

/// A data grid's row template is its slot: each materialized row is a
/// probe, bound with the handler.
fn grid_row(p: &mut data_grid::Probe, _: usize, _: &()) {
    *p = data_grid::probe();
}

fn grid() -> DataGrid<data_grid::Probe, (), 2> {
    DataGrid::new(["Name", "Size"], 20, 28.0, grid_row)
}

// The composites: own size only (no slot a caller fills).
tree!(rich_editor, RichTextEditor);
tree!(search_field, SearchField);
tree!(number_input, NumberInput);
tree!(markdown, Markdown);
tree!(selectable, Selectable);
tree!(pick_list, PickList<4>);
tree!(color_picker, ColorPicker);
tree!(menu_bar, MenuBar);
tree!(select, Select<App, ()>);
tree!(video, Video<App>);
// M98/T98.9: found from the program (its × is a second row of its table),
// which no `layout` spelling had shown the old scan.
tree!(toast, Toast<String>);

// The leaves that paint text (M100/T100.2): their parts are text runs,
// and every catalogue leaf that paints one has a case
// (`fulgurite-widgets/tests/a11y_roles.rs`,
// `every_catalogue_text_leaf_has_an_own_size_case`).
tree!(label, Label<String>);
tree!(button, Button<App, String>);
tree!(text_input, TextInput<String>);
tree!(text_area, TextArea<String>);
tree!(option_list, OptionList<2>);
tree!(tabs, Tabs<2>);
tree!(command_list, CommandList);
tree!(pagination, Pagination);
tree!(tree_view, Tree<2>);
tree!(rich_text, RichText);
tree!(vector_text, VectorText<String>);
tree!(badge, Badge<String>);
tree!(chip, Chip<String, App>);
tree!(avatar, Avatar<String>);

const LONG: &str = "a sentence long enough to pass two hundred pixels unwrapped";
const LONG_ENTRIES: [fulgurite::menu::MenuEntry; 2] =
    [fulgurite::menu::MenuEntry::new("an entry long enough to pass two hundred pixels", 1), fulgurite::menu::MenuEntry::new("Save", 2)];

// Core's hand-written containers (M97/T97.5, R-k-core-frame-2):
// The parsed index holds every core `impl Node` to a case (M98/T98.9).
tree!(list, fulgurite::hatch::List<Probe>);
tree!(isle, fulgurite::hatch::Dyn<App>);
tree!(repeat, fulgurite::repeat::Repeat<Probe, ()>);
// The branch not shown is hidden, so its probe would never be laid out.
tree!(either, fulgurite::hatch::Either<Probe, Spacer>);
tree!(option, Option<Probe>);

// The same wrappers with a `None` in every slot (M104/T104.0).
type No<P> = Option<P>;
tree!(card_none, Card<No<Probe>>);
tree!(glass_none, Glass<No<Probe>>);
tree!(labelled_none, Labelled<No<Probe>>);
tree!(pin_none, Pin<No<Probe>>);
tree!(pop_none, Pop<App, No<Probe>>);
tree!(tooltip_none, Tooltip<No<Probe>>);
tree!(context_menu_none, ContextMenu<No<Probe>>);
tree!(scroll_view_none, ScrollView<No<Probe>>);
tree!(veil_none, Modal<No<Probe>>);
tree!(app_bar_none, AppBar<&'static str, No<Probe>, No<Probe>>);
tree!(pull_none, PullToRefresh<No<Probe>>);
tree!(split_pane_none, SplitPane<No<Probe>, No<Probe>>);
tree!(collapsible_none, Collapsible<No<Probe>>);
tree!(pane_grid_none, PaneGrid<No<Probe>, No<Probe>, No<Probe>, No<Probe>>);
tree!(popup_none, Popup<No<Probe>>);
tree!(either_none, fulgurite::hatch::Either<No<Probe>, Spacer>);
tree!(option_none, Option<No<Probe>>);

/// One own-size case: its name, and the run answering what overflowed.
type Case = (&'static str, Box<dyn FnOnce() -> Vec<(usize, f32)>>);

fn apps() -> Vec<Case> {
    vec![
        // own-size: Card
        ("Card", Box::new(|| own_size("Card", card::with(Card::new(card::probe()))))),
        // own-size: Glass
        ("Glass", Box::new(|| own_size("Glass", glass::with(Glass::new(glass::probe()))))),
        // own-size: Labelled
        ("Labelled", Box::new(|| own_size("Labelled", labelled::with(Labelled::new(labelled::probe(), "Volume"))))),
        // own-size: Pin
        ("Pin", Box::new(|| own_size("Pin", pin::with(Pin::new(pin::probe(), 0.0, 0.0))))),
        // own-size: Pop
        ("Pop", Box::new(|| own_size("Pop", pop::with(Pop::new(pop::probe()))))),
        // own-size: Tooltip
        ("Tooltip", Box::new(|| own_size("Tooltip", tooltip::with(Tooltip::new(tooltip::probe(), "tip"))))),
        // own-size: ContextMenu
        ("ContextMenu", Box::new(|| own_size("ContextMenu", context_menu::with(ContextMenu::new(context_menu::probe(), &[]))))),
        // own-size: ScrollView
        ("ScrollView", Box::new(|| own_size("ScrollView", scroll_view::with(ScrollView::new(scroll_view::probe()))))),
        // own-size: Veil
        ("Veil", Box::new(|| {
            let mut m = Modal::new(veil::probe());
            m.open();
            own_size("Veil", veil::with(m))
        })),
        // own-size: AppBar
        ("AppBar", Box::new(|| own_size("AppBar", app_bar::with(AppBar::with("Title", app_bar::probe(), app_bar::probe()))))),
        // own-size: PullToRefresh
        ("PullToRefresh", Box::new(|| own_size("PullToRefresh", pull::with(PullToRefresh::new(pull::probe()))))),
        // own-size: SplitPane
        ("SplitPane", Box::new(|| own_size("SplitPane", split_pane::with(SplitPane::new(split_pane::probe(), split_pane::probe()))))),
        // own-size: Collapsible
        ("Collapsible", Box::new(|| {
            let mut c = Collapsible::new("Section", collapsible::probe());
            c.set_open(true);
            own_size("Collapsible", collapsible::with(c))
        })),
        // own-size: PaneGrid
        ("PaneGrid", Box::new(|| {
            let p = pane_grid::probe;
            own_size("PaneGrid", pane_grid::with(PaneGrid::new(p(), p(), p(), p())))
        })),
        // own-size: Popup (its content floats, so only the box itself is asked)
        ("Popup", Box::new(|| {
            let mut p = Popup::new(popup::probe());
            p.open = true;
            own_size("Popup", popup::with(p))
        })),
        // own-size: DataGrid (its rows are an arena, so the main table
        // holds the grid's own parts)
        ("DataGrid", Box::new(|| own_size("DataGrid", data_grid::with(grid())))),
        // own-size: RichTextEditor
        ("RichTextEditor", Box::new(|| own_size("RichTextEditor", rich_editor::with(RichTextEditor::new("# Title\n\nsome **bold** text"))))),
        // own-size: SearchField
        ("SearchField", Box::new(|| {
            own_size("SearchField", search_field::with(SearchField::new("a query long enough to fill any field it is typed into")))
        })),
        // own-size: NumberInput
        ("NumberInput", Box::new(|| field_size("NumberInput", "1500000000000000000000000000000.00", number_input::with(NumberInput::new(1.5e30, 0.0, 1e31, 0.5))))),
        // own-size: Markdown
        ("Markdown", Box::new(|| leaf_size("Markdown", "A paragraph of markdown long enough to wrap at two hundred pixels.", markdown::with(Markdown::new("A paragraph of **markdown** long enough to wrap at two hundred pixels."))))),
        // own-size: Selectable
        ("Selectable", Box::new(|| leaf_size("Selectable", "selectable text long enough to wrap inside its own box", selectable::with(Selectable::new("selectable text long enough to wrap inside its own box"))))),
        // own-size: Label
        ("Label", Box::new(|| leaf_size("Label", LONG, label::with(Label::new(LONG.into()))))),
        // own-size: Button
        ("Button", Box::new(|| leaf_size("Button", LONG, {
            let mut b = Button::<button::App, String>::default();
            b.label = LONG.into();
            button::with(b)
        }))),
        // own-size: TextInput
        ("TextInput", Box::new(|| field_size("TextInput", LONG, text_input::with(TextInput::new(LONG))))),
        // own-size: TextArea
        ("TextArea", Box::new(|| leaf_size("TextArea", LONG, text_area::with(TextArea::new(LONG))))),
        // own-size: OptionList
        ("OptionList", Box::new(|| leaf_size("OptionList", LONG, option_list::with(OptionList::new([LONG, "two"]))))),
        // own-size: Strip
        ("Strip", Box::new(|| leaf_size("Strip", "a first tab with a long title", tabs::with(Tabs::new(["a first tab with a long title", "a second tab with a long title"]))))),
        // own-size: CommandList
        ("CommandList", Box::new(|| leaf_size("CommandList", "an entry long enough to pass two hundred pixels", command_list::with(CommandList::new(&LONG_ENTRIES))))),
        // own-size: Pagination
        ("Pagination", Box::new(|| leaf_size("Pagination", "1 … 49999 50000 50001 … 100000", pagination::with(Pagination::new(100_000))))),
        // own-size: Tree
        ("Tree", Box::new(|| leaf_size("Tree", LONG, tree_view::with(Tree::new([Branch::new(LONG, 0), Branch::new("leaf", 1)]))))),
        // own-size: RichText
        ("RichText", Box::new(|| leaf_size("RichText", LONG, rich_text::with(RichText::new(LONG))))),
        // own-size: VectorText
        ("VectorText", Box::new(|| leaf_size("VectorText", LONG, vector_text::with(VectorText::new(LONG.into(), 0.0))))),
        // own-size: Badge
        ("Badge", Box::new(|| leaf_size("Badge", LONG, badge::with(Badge::new(LONG.into()))))),
        // own-size: Chip
        ("Chip", Box::new(|| leaf_size("Chip", LONG, chip::with(Chip::new(LONG.into()))))),
        // own-size: Avatar
        ("Avatar", Box::new(|| leaf_size("Avatar", LONG, {
            let mut a = Avatar::<String>::default();
            a.set(LONG.into());
            avatar::with(a)
        }))),
        // own-size: Chooser
        ("Chooser", Box::new(|| own_size("Chooser", pick_list::with(PickList::new(["One", "Two", "Three", "Four"]))))),
        // own-size: Picker
        ("Picker", Box::new(|| own_size("Picker", color_picker::with(ColorPicker::new())))),
        // own-size: MenuBar (open, or its one part, the menu, is not laid out)
        ("MenuBar", Box::new(|| {
            let mut m = MenuBar::new(&MENU);
            m.open(0, true);
            own_size("MenuBar", menu_bar::with(m))
        })),
        // own-size: Select
        ("Select", Box::new(|| own_size("Select", select::with(Select::default())))),
        // own-size: List
        ("List", Box::new(|| {
            let l = fulgurite::hatch::List::new(vec![list::probe(), list::probe()]);
            own_size_rows("List", list::with(l), |a| (0..a.ui.w.len()).map(|k| a.ui.w.item_state(k, 0)).collect())
        })),
        // own-size: Dyn
        ("Dyn", Box::new(|| {
            own_size_rows("Dyn", isle::with(fulgurite::hatch::Dyn::new(isle::probe())), |a| vec![a.ui.w.inner_state(0)])
        })),
        // own-size: Repeat
        ("Repeat", Box::new(|| {
            let r = fulgurite::repeat::Repeat::new(2, 30.0, fulgurite::repeat::noop_bind);
            own_size_rows("Repeat", repeat::with(r), |a| (0..2).map(|k| a.ui.w.row_state(k)).collect())
        })),
        // own-size: Either
        ("Either", Box::new(|| own_size("Either", either::with(fulgurite::hatch::Either::new(either::probe(), Spacer))))),
        // own-size: Option
        ("Option", Box::new(|| own_size("Option", option::with(Some(option::probe()))))),
        // own-size: Toast (shown, closable: its × is a part)
        ("Toast", Box::new(|| {
            let mut t = Toast::new(String::from("a message long enough to wrap inside a toast two hundred pixels wide"));
            t.closable = true;
            t.show(None);
            own_size("Toast", toast::with(t))
        })),
        // own-size: Video
        ("Video", Box::new(|| {
            own_size("Video", video::with(Video::new(fulgurite::display::ImageId(1), fulgurite::Size { w: 320.0, h: 180.0 })))
        })),
    ]
}

#[test]
fn every_container_keeps_its_content_inside_its_own_box() {
    let mut over = Vec::new();
    for (name, run) in apps() {
        let o = run();
        if !o.is_empty() {
            over.push(format!("{name}: {} node(s) end past its edge: {o:?}", o.len()));
        }
    }
    assert!(over.is_empty(), "laid out across the offer, not inside the own box (M57/B26):\n{}", over.join("\n"));
}

// ---- forwarding ------------------------------------------------------

#[test]
fn every_slot_forwards_its_handlers() {
    let mut dead: Vec<String> = Vec::new();
    let mut check = |name: &str, d: Vec<u32>| {
        if !d.is_empty() {
            dead.push(format!("{name}: probes {d:?} pressed and their handlers never ran"));
        }
    };
    // forwards: Card
    check("Card", forwards("Card", card::with(Card::new(card::probe())), card::hits));
    // forwards: Glass
    check("Glass", forwards("Glass", glass::with(Glass::new(glass::probe())), glass::hits));
    // forwards: Labelled
    check("Labelled", forwards("Labelled", labelled::with(Labelled::new(labelled::probe(), "Volume")), labelled::hits));
    // forwards: Pin
    check("Pin", forwards("Pin", pin::with(Pin::new(pin::probe(), 0.0, 0.0)), pin::hits));
    // forwards: Pop
    check("Pop", forwards("Pop", pop::with(Pop::new(pop::probe())), pop::hits));
    // forwards: Tooltip
    check("Tooltip", forwards("Tooltip", tooltip::with(Tooltip::new(tooltip::probe(), "tip")), tooltip::hits));
    // forwards: ContextMenu
    check("ContextMenu", forwards("ContextMenu", context_menu::with(ContextMenu::new(context_menu::probe(), &[])), context_menu::hits));
    // forwards: ScrollView
    check("ScrollView", forwards("ScrollView", scroll_view::with(ScrollView::new(scroll_view::probe())), scroll_view::hits));
    // forwards: Veil
    let mut m = Modal::new(veil::probe());
    m.open();
    check("Veil", forwards("Veil", veil::with(m), veil::hits));
    // forwards: AppBar
    check("AppBar", forwards("AppBar", app_bar::with(AppBar::with("Title", app_bar::probe(), app_bar::probe())), app_bar::hits));
    // forwards: PullToRefresh
    check("PullToRefresh", forwards("PullToRefresh", pull::with(PullToRefresh::new(pull::probe())), pull::hits));
    // forwards: SplitPane
    check("SplitPane", forwards("SplitPane", split_pane::with(SplitPane::new(split_pane::probe(), split_pane::probe())), split_pane::hits));
    // forwards: Collapsible
    let mut c = Collapsible::new("Section", collapsible::probe());
    c.set_open(true);
    check("Collapsible", forwards("Collapsible", collapsible::with(c), collapsible::hits));
    // forwards: PaneGrid
    let p = pane_grid::probe;
    check("PaneGrid", forwards("PaneGrid", pane_grid::with(PaneGrid::new(p(), p(), p(), p())), pane_grid::hits));
    // forwards: Popup
    let mut pp = Popup::new(popup::probe());
    pp.open = true;
    check("Popup", forwards("Popup", popup::with(pp), popup::hits));
    // forwards: DataGrid -- its probes are rows of an arena, not main-table
    // nodes, so they are found by hit-testing the first row
    check("DataGrid", grid_forwards());
    // forwards: List -- an arena, as DataGrid's
    let l = fulgurite::hatch::List::new(vec![list::probe(), list::probe()]);
    check("List", arena_forwards("List", list::with(l), list::hits));
    // forwards: Repeat -- an arena, each row bound to a probe
    let r = fulgurite::repeat::Repeat::new(2, 30.0, |p: &mut repeat::Probe, _: usize, _: &()| *p = repeat::probe());
    check("Repeat", arena_forwards("Repeat", repeat::with(r), repeat::hits));
    // forwards: Either -- the shown branch's probe
    check("Either", forwards("Either", either::with(fulgurite::hatch::Either::new(either::probe(), Spacer)), either::hits));
    // forwards: Option -- the held widget's probe (M98/T98.9: the old scan
    // read only `pub struct`s, and `Option` is std's)
    check("Option", forwards("Option", option::with(Some(option::probe())), option::hits));
    assert!(dead.is_empty(), "a wrapper routes no handler to what it holds:\n{}", dead.join("\n"));
}

/// Press the probe button in a data grid's first row; answers the
/// grid's index when its handler did not run.
fn grid_forwards() -> Vec<u32> {
    arena_forwards("DataGrid", data_grid::with(grid()), data_grid::hits)
}

/// Press the probe button in the first row of an arena (`DataGrid`'s
/// rows, core's `List` and `Repeat`): its probes are not main-table
/// nodes, so the wrapper's area is scanned for a point whose hit lands on
/// node 1 of a row (the probe column is 0, its button 1). Answers the
/// wrapper's index when the handler did not run.
fn arena_forwards<A: App>(name: &str, app: A, hits: fn(&A) -> &[u32]) -> Vec<u32> {
    let mut h: Host<A> = Host::new(app, WINDOW.0, WINDOW.1);
    h.set_stylesheet(&[Rule::new(Selector::Class("probe-box"), Patch::new().width(Length::Shrink))]);
    h.pump();
    h.pump();
    let w = fulgurite::style::index_of_wid(<A::Tree as Widget>::SUB_TABLE, "w").unwrap();
    let g = h.states[w];
    let mut at = None;
    'scan: for dy in 0..(g.size.h as i32) {
        for dx in 0..(g.size.w as i32) {
            let (x, y) = (g.pos.x + dx as f32 + 0.5, g.pos.y + dy as f32 + 0.5);
            if let Some(t) = h.hit_at(x, y) {
                if t.inner.is_some_and(|inn| inn.node == 1) {
                    at = Some((x + 2.0, y + 2.0, t.inner.unwrap().row));
                    break 'scan;
                }
            }
        }
    }
    let (x, y, row) = at.unwrap_or_else(|| panic!("{name}: setup: no point of the wrapper lands on a row's probe button"));
    let before = hits(&h.app).len();
    h.click(x, y);
    h.pump();
    h.pump();
    let ran = hits(&h.app).len() > before;
    println!("{name:16} row {row}'s probe pressed at ({x}, {y}): handler ran {ran}");
    if ran {
        Vec::new()
    } else {
        vec![w as u32]
    }
}

// ---- flow presence ---------------------------------------------------

/// Lay `app` out with every slot of `#w` empty and answer a mismatch
/// between what the wrapper says of its flow and the box it was left with.
///
/// `#w` is styled a 50 x 20 box padded 8 on every side, so a wrapper that
/// has a box of its own (`Glass`, `Pop`: an empty one is still a box a
/// sheet can size, as an empty derived column is) shows it and must
/// answer `true`; one left with no area under that sheet is laid out as
/// exactly what it holds, and must forward (`Tooltip`, `ContextMenu`).
fn presence<A: App>(name: &str, app: A, in_flow: fn(&A) -> bool) -> Option<String> {
    use fulgurite::style::Edges;
    let mut h: Host<A> = Host::new(app, WINDOW.0, WINDOW.1);
    h.set_stylesheet(&[Rule::new(
        Selector::Id("w"),
        Patch::new().width(Length::Fixed(50.0)).height(Length::Fixed(20.0)).padding(Edges::all(8.0)),
    )]);
    h.pump();
    h.pump();
    let w = fulgurite::style::index_of_wid(<A::Tree as Widget>::SUB_TABLE, "w").expect("#w");
    let s = h.states[w].size;
    let area = s.w * s.h;
    let says = in_flow(&h.app);
    println!("{name:18} empty: box {:>6.1} x {:>6.1} (area {area:>9.1}), in_flow {says}", s.w, s.h);
    (says != (area > 0.0)).then(|| format!("{name}: a box of {:.1} x {:.1} with every slot empty, and `in_flow` answers {says}", s.w, s.h))
}

#[test]
fn every_wrapper_answers_in_flow_as_its_box_does() {
    let mut bad: Vec<String> = Vec::new();
    let mut check = |r: Option<String>| bad.extend(r);
    // presence: Card
    check(presence("Card", card_none::with(Card::new(None)), card_none::in_flow));
    // presence: Glass
    check(presence("Glass", glass_none::with(Glass::new(None)), glass_none::in_flow));
    // presence: Labelled
    check(presence("Labelled", labelled_none::with(Labelled::new(None, "Volume")), labelled_none::in_flow));
    // presence: Pin
    check(presence("Pin", pin_none::with(Pin::new(None, 0.0, 0.0)), pin_none::in_flow));
    // presence: Pop
    check(presence("Pop", pop_none::with(Pop::new(None)), pop_none::in_flow));
    // presence: Tooltip
    check(presence("Tooltip", tooltip_none::with(Tooltip::new(None, "tip")), tooltip_none::in_flow));
    // presence: ContextMenu
    check(presence("ContextMenu", context_menu_none::with(ContextMenu::new(None, &[])), context_menu_none::in_flow));
    // presence: ScrollView
    check(presence("ScrollView", scroll_view_none::with(ScrollView::new(None)), scroll_view_none::in_flow));
    // presence: Veil -- open, and closed
    let mut m = Modal::new(None);
    m.open();
    check(presence("Veil (open)", veil_none::with(m), veil_none::in_flow));
    check(presence("Veil (closed)", veil_none::with(Modal::new(None)), veil_none::in_flow));
    // presence: AppBar
    check(presence("AppBar", app_bar_none::with(AppBar::with("Title", None, None)), app_bar_none::in_flow));
    // presence: PullToRefresh
    check(presence("PullToRefresh", pull_none::with(PullToRefresh::new(None)), pull_none::in_flow));
    // presence: SplitPane
    check(presence("SplitPane", split_pane_none::with(SplitPane::new(None, None)), split_pane_none::in_flow));
    // presence: Collapsible -- open, and shut
    let mut c = Collapsible::new("Section", None);
    c.set_open(true);
    check(presence("Collapsible (open)", collapsible_none::with(c), collapsible_none::in_flow));
    check(presence("Collapsible (shut)", collapsible_none::with(Collapsible::new("Section", None)), collapsible_none::in_flow));
    // presence: PaneGrid
    check(presence("PaneGrid", pane_grid_none::with(PaneGrid::new(None, None, None, None)), pane_grid_none::in_flow));
    // presence: Popup -- open, and closed
    let mut pp = Popup::new(None);
    pp.open = true;
    check(presence("Popup (open)", popup_none::with(pp), popup_none::in_flow));
    check(presence("Popup (closed)", popup_none::with(Popup::new(None)), popup_none::in_flow));
    // presence: DataGrid -- its slot is a row template in an arena, never
    // absent from the main table; the grid's header is a box of its own
    // presence: List -- an arena: an empty list is still its own box
    // presence: Repeat -- an arena, as List's
    // presence: Either -- the shown branch, empty
    check(presence("Either", either_none::with(fulgurite::hatch::Either::new(None, Spacer)), either_none::in_flow));
    // presence: Option -- `Some(None)`, which must forward to the `None`
    check(presence("Option", option_none::with(Some(None)), option_none::in_flow));
    // Every `forwards:` case has a `presence:` case, read from this file.
    let src = include_str!("wrapper_contract.rs");
    let names = |tag: &str| -> std::collections::BTreeSet<String> {
        src.lines().filter_map(|l| l.trim().strip_prefix(tag)).map(|r| r.split_whitespace().next().unwrap_or("").to_string()).collect()
    };
    let (fw, pr) = (names("// forwards: "), names("// presence: "));
    let missing: Vec<_> = fw.difference(&pr).collect();
    println!("{} forwards: cases, {} presence: cases, missing {missing:?}", fw.len(), pr.len());
    assert!(fw.len() > 15, "setup: read {} forwards: cases from this file", fw.len());
    assert!(missing.is_empty(), "a slotted wrapper has no presence: case: {missing:?}");
    assert!(bad.is_empty(), "a wrapper answers `in_flow` against its own box (M104/T104.0):\n{}", bad.join("\n"));
}
