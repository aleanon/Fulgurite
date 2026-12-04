//! **Every hand-written container keeps the wrapper contract** —
//! M96/T96.2 (`docs/plan-review-fixes-c2108d4e.md`, R-j-text-1).
//!
//! - **Own size** (M57/B26): a wrapper lays its children out inside its
//!   own box, not across what it was offered. Each type is put at
//!   `Fixed(200)` in a 400 px column and every in-flow node of its
//!   subtree must end inside it (a node under a `Popup`, which floats its
//!   content, is out of flow and not asked). A `Fixed(220)` `SearchField`
//!   once laid its field out 148 px past its own edge; R5 found
//!   `RichTextEditor` and `Labelled` doing it after three sweeps.
//!
//! **One case per hand-written container in `fulgurite-widgets`** (a type
//! whose `layout` lays out a field). Each case's setup is asserted: the
//! wrapper is 200 wide, and something in it was laid out.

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
        ("NumberInput", Box::new(|| own_size("NumberInput", number_input::with(NumberInput::new(1.5, 0.0, 10.0, 0.5))))),
        // own-size: Markdown
        ("Markdown", Box::new(|| own_size("Markdown", markdown::with(Markdown::new("A paragraph of **markdown** long enough to wrap at two hundred pixels."))))),
        // own-size: Selectable
        ("Selectable", Box::new(|| own_size("Selectable", selectable::with(Selectable::new("selectable text long enough to wrap inside its own box"))))),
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
