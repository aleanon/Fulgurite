//! **A fill table written in `.lss`** — M64/T64.4
//! (`docs/plan-lss-parity.md`, T63.5 re-scoped).
//!
//! `@fills` lowers to a table of `Fill`s, `include_lss_fills!` at build
//! time and `lss::load_fills` at run time, and `background-fill: hero`
//! to the entry's index. Three gates:
//!
//! - **field by field**: both readers' tables equal a hand-written one,
//!   the table `tests/fill.rs` drives (a role stop and a literal one);
//! - **a role stop follows the palette in a rendered frame**: the sheet's
//!   `#panel` paints the `hero` entry, whose first stop is `$accent`, and
//!   `Host::set_palette` moves the painted stop from `LIGHT`'s accent to
//!   `DARK`'s — which a stop lowered as its resolved colour cannot do;
//! - **the rules agree**: `include_lss!` and `lss::load` on the same file.
//!
//! A name the table lacks is a build error, held in `fulgurite-lss`'s own
//! tests and by `fail_fill_name` under `tests/ui-lss`.

use fulgurite::display::{GradShape, Stops};
use fulgurite::style::{Fill, Palette, Role, Rule};
use fulgurite::{include_lss, include_lss_fills, App as DeriveApp, Cmd, Color, StaticTree, Widget};
use fulgurite_shell::{lss, Host};
use fulgurite_widgets::ops::{Button, Label};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Panel {
    note: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("panel")]
    panel: Panel,
    #[widget_id("go")]
    go: Button<FillApp>,
}

#[derive(DeriveApp, Default)]
struct FillApp {
    #[tree]
    ui: Ui,
}

const A: Color = Color(200, 30, 30, 255);
const B: Color = Color(30, 30, 200, 255);

/// The table written by hand: `tests/fill.rs`'s two entries, the first
/// linear left to right (CSS's `90deg`), the second radial with its first
/// stop named by role — whose literal colour is transparent until the
/// host resolves it.
const BY_HAND: [Fill; 2] = [
    Fill::new(Stops { at: [0, 255, 0, 0], color: [A, B, A, A], len: 2 }, GradShape::Linear { angle: 0.0 }),
    Fill::new(
        Stops { at: [0, 255, 0, 0], color: [Color(0, 0, 0, 0), B, Color(0, 0, 0, 0), Color(0, 0, 0, 0)], len: 2 },
        GradShape::Radial { center: [0.5, 0.5], radius: 1.0 },
    )
    .role(0, Role::Accent),
];

const FILLS: &[Fill] = include_lss_fills!("lss_fills.lss");
const SHEET: &[Rule] = include_lss!(Ui, "lss_fills.lss");

fn path() -> String {
    format!("{}/tests/lss_fills.lss", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn both_readers_lower_the_table_a_person_writes_field_by_field() {
    assert_eq!(fulgurite_lss::lower::MAX_STOPS, fulgurite::display::MAX_STOPS, "the lowering's mirror of MAX_STOPS");
    let read = lss::load_fills(path()).expect("lss_fills.lss");
    println!("include_lss_fills!: {FILLS:?}\nload_fills:         {read:?}");
    assert_eq!(FILLS.len(), BY_HAND.len(), "setup: two entries");
    for (k, want) in BY_HAND.iter().enumerate() {
        assert_eq!(FILLS[k].stops, want.stops, "entry {k}: include_lss_fills!'s stops");
        assert_eq!(FILLS[k].roles, want.roles, "entry {k}: include_lss_fills!'s roles");
        assert_eq!(FILLS[k].shape, want.shape, "entry {k}: include_lss_fills!'s shape");
        assert_eq!(read[k], *want, "entry {k}: load_fills");
    }
    assert_eq!(FILLS, &BY_HAND[..]);
}

#[test]
fn include_lss_and_load_agree_on_the_fill_sheet() {
    let read = lss::load(path(), None).expect("lss_fills.lss");
    assert!(!SHEET.is_empty(), "setup: the sheet lowered to rules");
    assert_eq!(SHEET, &read[..]);
}

#[test]
fn a_role_stop_follows_set_palette_in_a_rendered_frame() {
    let mut h: Host<FillApp> = Host::new(FillApp::default(), 300, 200);
    h.set_fills(FILLS);
    h.set_stylesheet(SHEET);
    h.pump();
    h.pump();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "panel").expect("#panel");
    println!("#panel: st.fill {} (setup: `hero` is entry 2)", h.states[i].fill);
    assert_eq!(h.states[i].fill, 2, "setup: `background-fill: hero` selected the second entry");
    let stop0 = |h: &Host<FillApp>| -> Vec<Color> {
        let r = fulgurite::ops::rect_of(&h.states[i]);
        h.list
            .cmds
            .iter()
            .filter_map(|c| match c {
                Cmd::Gradient { rect, stops, .. } if *rect == r => Some(stops.color[0]),
                _ => None,
            })
            .collect()
    };
    let light = stop0(&h);
    println!("light: stop 0 {light:?} (want LIGHT.accent {:?})", Palette::LIGHT.accent);
    assert_eq!(light, [Palette::LIGHT.accent], "the panel painted its fill, resolved against the host's palette");
    assert_ne!(Palette::LIGHT.accent, Palette::DARK.accent, "setup: the palettes differ where probed");
    h.set_palette(Palette::DARK);
    h.pump();
    let dark = stop0(&h);
    println!("dark: stop 0 {dark:?} (want DARK.accent {:?})", Palette::DARK.accent);
    assert_eq!(dark, [Palette::DARK.accent], "the role stop did not follow the palette");
}
