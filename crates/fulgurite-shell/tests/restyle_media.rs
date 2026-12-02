//! **`restyle_subtree` cascades the sheet in force, `@media` blocks
//! included** — M94/T94.6 (`docs/plan-review-fixes-282f4ac4.md`), closing
//! R-h-shell-4 (`docs/results-review-282f4ac4.md`).
//!
//! `Host::restyle_subtree` cascaded the subtree with the sheet it was
//! handed, and only afterwards composed that sheet with the `@media`
//! blocks that match (`hooks::keep_sheet`, M64/T64.7). So a class toggle
//! on a window whose media block matched dropped the media styling inside
//! the subtree until something cascaded the whole tree, while
//! `Host::stylesheet()` reported the composed sheet as the one in force.
//! The widget-state watch was fed the uncomposed sheet too, so a state
//! named only inside a media block stopped restyling. Its debug
//! cross-check compared with a full cascade under the same uncomposed
//! sheet, and outside the subtree only, so it stayed quiet.
//!
//! Each case prints the quantity beside what it should be.

use fulgurite::style::{Complex, Media, MediaQuery, Patch, Rule, Selector, Simple, StateSet};
use fulgurite::{App as DeriveApp, Color, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Label;
use fulgurite_widgets::CheckBox;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    #[widget_id("note")]
    note: Label,
    #[widget_id("agree")]
    agree: CheckBox<MediaApp>,
}

#[derive(DeriveApp, Default)]
struct MediaApp {
    #[tree]
    ui: Ui,
}

const CHECKED_BG: Color = Color(0, 90, 200, 255);
const AGREE_CHECKED: Selector = Selector::Complex(&Complex::new(&[Simple::Id("agree"), Simple::State(StateSet::CHECKED)], &[]));

const SHEET: &[Rule] = &[
    Rule::new(Selector::Id("title"), Patch::new().font_size(14.0)),
    // No paint-time dims, so the colour the checkbox paints is the cascade's.
    Rule::new(Selector::Kind("checkbox"), Patch::new().hover_dim(0.0).pressed_dim(0.0)),
];
/// A block that matches every viewport: the title larger, and the
/// checkbox's checked state named here alone.
const MEDIA_RULES: &[Rule] = &[
    Rule::new(Selector::Id("title"), Patch::new().font_size(30.0)),
    Rule::new(AGREE_CHECKED, Patch::new().background(CHECKED_BG)),
];
const MEDIA: &[Media] = &[Media::new(&[MediaQuery::ALL], MEDIA_RULES)];

fn at(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid)
}

fn host() -> Host<MediaApp> {
    let mut h: Host<MediaApp> = Host::new(MediaApp::default(), 500, 300);
    h.set_stylesheet(SHEET);
    h.set_media(MEDIA);
    h.pump();
    h
}

#[test]
fn restyle_subtree_keeps_the_media_rules_that_match() {
    let mut h = host();
    let t = at("title");
    println!("after set_media: title font_size style {} laid out {}", h.styles[t].font_size, h.states[t].font_size);
    assert_eq!(h.styles[t].font_size, 30.0, "setup: the media block did not apply");
    // The same sheet, re-applied to the title's subtree alone: what a class
    // toggle does.
    assert!(h.restyle_subtree(SHEET, "title"), "setup: `#title` matched nothing");
    h.pump();
    println!(
        "after restyle_subtree(same sheet): title font_size style {} laid out {} (wanted 30)",
        h.styles[t].font_size, h.states[t].font_size
    );
    assert_eq!(h.styles[t].font_size, 30.0, "restyle_subtree dropped the media block's rule from the subtree");
    assert_eq!(h.states[t].font_size, 30.0, "the frame laid the title out at another size");
}

#[test]
fn a_state_named_in_a_media_block_is_still_watched_after_restyle_subtree() {
    let mut h = host();
    let a = at("agree");
    assert!(h.restyle_subtree(SHEET, "title"), "setup: `#title` matched nothing");
    h.pump();
    let rest = h.states[a].bg;
    assert_ne!(rest, CHECKED_BG, "setup: `#agree` rests checked");
    h.app.ui.agree.on = true;
    assert!(h.invalidate("agree"), "setup: `#agree` is not addressable");
    h.pump();
    println!("after checking #agree: bg {:?} (rest {rest:?}, wanted {CHECKED_BG:?})", h.states[a].bg);
    assert_eq!(h.states[a].bg, CHECKED_BG, "`#agree:checked`, named in a media block, stopped being watched");
}
