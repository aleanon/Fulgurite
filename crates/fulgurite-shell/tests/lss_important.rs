//! **`!important` in `.lss`** — M64/T64.5 (`docs/plan-lss-parity.md`,
//! Q9 answered yes).
//!
//! An important declaration is split off its rule into a rule of its own
//! in the important tier (`Complex::important`), which sorts above every
//! unimportant rule; a sheet is sorted when it is built, so the tier is a
//! sort key and the cascade does not change. Cascaded through a `Host`,
//! from both readers:
//!
//! - an important `color` beats a later, more specific rule (`#title`);
//! - two important rules order by specificity, not by source (`#note`);
//! - the declarations beside an important one keep their rule's place, so
//!   `#title`'s later, more specific `font-size` still wins;
//! - an `@sheet` block's rule, which comes after the top level, does not
//!   beat a top-level important one;
//! - `include_lss!` and `lss::load` lower the same rules.

use fulgurite::style::Rule;
use fulgurite::{include_lss, App as DeriveApp, Color, StaticTree, Widget};
use fulgurite_shell::{lss, Host};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("title")]
    #[widget_class("loud")]
    title: Label,
    #[widget_id("note")]
    #[widget_class("n")]
    note: Label,
}

#[derive(DeriveApp, Default)]
struct LoudApp {
    #[tree]
    ui: Ui,
}

const SHEET: &[Rule] = include_lss!(Ui, "lss_important.lss");
const CALM: &[Rule] = include_lss!(Ui, "lss_important.lss", calm);

fn path() -> String {
    format!("{}/tests/lss_important.lss", env!("CARGO_MANIFEST_DIR"))
}

/// `(#title's colour, #title's font size, #note's colour)` once `sheet`
/// has cascaded.
fn cascaded(sheet: &[Rule]) -> (Color, f32, Color) {
    let mut h: Host<LoudApp> = Host::new(LoudApp::default(), 300, 200);
    h.set_stylesheet(sheet);
    h.pump();
    let at = |wid| fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid);
    let (t, n) = (at("title"), at("note"));
    (h.states[t].fg, h.states[t].font_size, h.states[n].fg)
}

#[test]
fn an_important_declaration_beats_a_more_specific_rule_from_both_readers() {
    let read = lss::load(path(), None).expect("lss_important.lss");
    let read_calm = lss::load(path(), Some("calm")).expect("lss_important.lss, calm");
    for (what, sheet) in [("include_lss!", SHEET), ("load", &read[..]), ("include_lss! calm", CALM), ("load calm", &read_calm[..])] {
        let (title, size, note) = cascaded(sheet);
        println!("{what}: #title color {title:?} font-size {size}, #note color {note:?}");
        assert_eq!(title, Color(0x11, 0x11, 0x11, 255), "{what}: `.loud`'s important colour lost to a more specific rule");
        assert_eq!(note, Color(0x44, 0x44, 0x44, 255), "{what}: two important rules did not order by specificity");
        assert_eq!(size, 20.0, "{what}: the declaration beside `!important` left its rule's place");
    }
}

#[test]
fn include_lss_and_load_agree_on_the_important_sheet() {
    for (block, compiled) in [(None, SHEET), (Some("calm"), CALM)] {
        let read = lss::load(path(), block).expect("lss_important.lss");
        println!("{block:?}: {} rules, the last {:?}", read.len(), read.last().map(|r| r.selector));
        assert!(compiled.iter().any(|r| matches!(r.selector, fulgurite::Selector::Complex(c) if c.is_important())), "setup: no rule in the tier");
        assert_eq!(compiled, &read[..], "{block:?}");
    }
}
