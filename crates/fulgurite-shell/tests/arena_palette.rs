//! **An arena that first appears under a dark palette paints dark, with
//! or without a stylesheet** — M94/T94.5
//! (`docs/plan-review-fixes-282f4ac4.md`), closing R-h-style-2
//! (`docs/results-review-282f4ac4.md`).
//!
//! An arena's style row is seeded under `Palette::LIGHT`
//! (`Arena::ensure_style`), and only the arena cascade puts the host's
//! palette into its roles (M57/A8). The driver's step 11 ran that cascade
//! only for a non-empty sheet, so an application with no stylesheet whose
//! `List` filled, or whose `Repeat` was replaced, after `set_palette`
//! painted the new rows in LIGHT's text colour on a dark page. One
//! unrelated rule made the sheet non-empty and the colours right.
//!
//! Each case runs with no sheet and with that one rule, and prints the
//! colour the row's text was drawn in beside both palettes'.

use fulgurite::display::{Cmd, Color, DisplayList};
use fulgurite::hatch::List;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::repeat::Repeat;
use fulgurite::retain::Incremental;
use fulgurite::style::{Palette, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    list: List<Label>,
    rows: Repeat<Label<String>, ()>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const UNRELATED: &[Rule] = &[Rule::new(Selector::Id("nothing-here"), Patch::new().radius(1.0))];

fn bind(l: &mut Label<String>, i: usize, _: &()) {
    fulgurite::bind::format_into(l, format_args!("row {i}"));
}

fn colour_of(list: &DisplayList, text: &str) -> Option<Color> {
    list.cmds.iter().find_map(|c| match c {
        Cmd::Text { text: t, color, .. } if list.str_of(*t) == text => Some(*color),
        _ => None,
    })
}

/// A host under `sheet`, switched to DARK and pumped with both arenas
/// empty; then `fill` gives one of them its first rows.
fn after_dark<I: Invalidation + Default>(sheet: &[Rule], fill: fn(&mut Ui), text: &str) -> Color {
    let mut h: Host<App, Incremental, I> = Host::new(App::default(), 300, 200);
    h.set_stylesheet(sheet);
    h.set_palette(Palette::DARK);
    h.pump();
    assert_eq!(colour_of(&h.list, text), None, "setup: `{text}` drawn before its arena existed");
    fill(&mut h.app.ui);
    h.invalidate_all();
    h.pump();
    colour_of(&h.list, text).unwrap_or_else(|| panic!("setup: `{text}` was not drawn"))
}

fn fill_list(ui: &mut Ui) {
    ui.list.items.push(Label::new("item"));
}

fn replace_rows(ui: &mut Ui) {
    ui.rows = Repeat::new(2, 20.0, bind);
}

fn new_arenas_follow_the_palette<I: Invalidation + Default>() {
    let mut wrong = Vec::new();
    for (how, fill, text) in [("a List filled", fill_list as fn(&mut Ui), "item"), ("a Repeat replaced", replace_rows, "row 1")] {
        for (sheet_name, sheet) in [("no sheet", &[][..]), ("one unrelated rule", UNRELATED)] {
            let got = after_dark::<I>(sheet, fill, text);
            println!(
                "{}: {how} after set_palette(DARK), {sheet_name}: drawn {got:?} (DARK.text {:?}, LIGHT.text {:?})",
                core::any::type_name::<I>(),
                Palette::DARK.text,
                Palette::LIGHT.text
            );
            if got != Palette::DARK.text {
                wrong.push(format!("{how}, {sheet_name}: {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "a new arena's row is not in the dark palette's text colour: {wrong:?}");
}

#[test]
fn a_new_arena_under_a_dark_palette_paints_dark_everything() {
    new_arenas_follow_the_palette::<Everything>();
}

#[test]
fn a_new_arena_under_a_dark_palette_paints_dark_boundaries() {
    new_arenas_follow_the_palette::<Boundaries<256>>();
}
