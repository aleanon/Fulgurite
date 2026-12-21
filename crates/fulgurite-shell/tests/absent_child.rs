//! **An absent child takes no fill share and no gap** — M104/T104.0
//! (GitHub #6, #7, #10; `docs/plan-issues-m104.md`).
//!
//! A derived row or column counts a child's gap and its `Fill` portion
//! before it lays the child out. `ops::takes_space` reads only the
//! cascaded `visible` flag, so a child that hides *itself* inside its own
//! `layout` — an `Option` that is `None`, a closed `Veil` (a `Modal`) —
//! was counted, and then laid out at zero: its share and its gap stayed
//! empty on screen. The three measurements of
//! `docs/results-issues-2026-12-20.md` are the three cases here, each
//! printed beside what it should be:
//!
//! - a 400 px column with a `None` fill sibling: the present child got
//!   200 px of 400 (#10);
//! - a closed modal under a full-height frame in a 1280×800 window: the
//!   frame ended 375 px short (#6);
//! - two `None` children before a label in a row with spacing 16: the
//!   label started 32 px in (#7).
//!
//! The query the parent asks is `Node::in_flow`, and a wrapper that holds
//! its child at its own index forwards it; `wrapper_contract.rs` holds
//! every slotted wrapper to answering it as its own box says.

use fulgurite::prelude::*;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Spacer;
use fulgurite_widgets::prelude::*;

fn at<A: fulgurite::event::App>(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<A::Tree as Widget>::SUB_TABLE, wid).unwrap_or_else(|| panic!("#{wid}"))
}

// ---- #10: a `None` fill sibling ---------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct FillCol {
    #[widget_id("gone")]
    gone: Option<Spacer>,
    #[widget_id("here")]
    here: Spacer,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct FillUi {
    #[widget_id("col")]
    col: FillCol,
}

#[derive(DeriveApp, Default)]
struct FillApp {
    #[tree]
    ui: FillUi,
}

#[test]
fn a_none_fill_sibling_takes_no_share() {
    let mut h: Host<FillApp> = Host::new(FillApp::default(), 300, 600);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("col"), Patch::new().height(Length::Fixed(400.0))),
        Rule::new(Selector::Id("gone"), Patch::new().height(Length::FILL)),
        Rule::new(Selector::Id("here"), Patch::new().height(Length::FILL)),
    ]);
    h.pump();
    h.pump();
    assert!(h.app.ui.col.gone.is_none(), "setup: the sibling is present");
    let root = h.states[at::<FillApp>("col")].size.h;
    let here = h.states[at::<FillApp>("here")].size.h;
    println!("a {root} px column, one `None` fill sibling: the present child is {here} px (wanted {root})");
    assert_eq!(root, 400.0, "setup: the column is not Fixed(400)");
    assert_eq!(here, root, "an absent `Option` took a fill portion: the present child got {here} of {root} px");
}

// ---- #6: a closed modal -----------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct PanelUi {
    body: Label<&'static str>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ModalUi {
    #[widget_id("frame")]
    frame: Spacer,
    #[widget_id("dialog")]
    dialog: Modal<PanelUi>,
}

#[derive(DeriveApp, Default)]
struct ModalApp {
    #[tree]
    ui: ModalUi,
}

#[test]
fn a_closed_modal_takes_no_share() {
    let mut h: Host<ModalApp> = Host::new(ModalApp::default(), 1280, 800);
    h.pump();
    h.pump();
    assert!(!h.app.ui.dialog.open, "setup: the modal is open");
    let frame = h.states[at::<ModalApp>("frame")].size.h;
    println!("a closed modal under a fill frame in 1280x800: the frame is {frame} px tall (wanted 800, {} short)", 800.0 - frame);
    assert_eq!(frame, 800.0, "a closed modal took a fill portion: the frame ends {} px short", 800.0 - frame);
}

// ---- #7: two `None` children in a spaced row --------------------------

#[derive(StaticTree, Default)]
#[widget(row, spacing = 16.0)]
struct RowUi {
    #[widget_id("a")]
    a: Option<Spacer>,
    #[widget_id("b")]
    b: Option<Spacer>,
    #[widget_id("text")]
    text: Label<&'static str>,
}

#[derive(DeriveApp, Default)]
struct RowApp {
    #[tree]
    ui: RowUi,
}

#[test]
fn two_none_children_take_no_gap() {
    let mut app = RowApp::default();
    app.ui.text = Label::new("label");
    let mut h: Host<RowApp> = Host::new(app, 400, 100);
    h.pump();
    h.pump();
    let t = h.states[at::<RowApp>("text")];
    assert!(t.size.w > 0.0, "setup: the label was not laid out");
    let inset = t.pos.x - h.states[0].pos.x;
    println!("two `None` children before a label in a row spaced 16: the label starts {inset} px in (wanted 0)");
    assert_eq!(inset, 0.0, "two absent children kept {inset} px of gaps");
}
