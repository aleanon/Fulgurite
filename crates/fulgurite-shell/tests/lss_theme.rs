//! **A `.lss` theme is the palette the program shows** — M62/T62.3
//! (`docs/plan-lss-selectors.md`).
//!
//! `lss_theme.lss` has a `@theme` of each core name, and two of names of
//! its own (`ocean extends dark`, `deep-ocean extends ocean`, 2026-11-23).
//! The program publishes the five as its palettes (`Program::palettes`),
//! which takes any name with no change to the host, and its page follows the
//! palette (`Program::page_from_palette`). The agent's `app.setPalette`
//! then selects each by name, the way a window's agent does:
//! `Local::from_program`, requests through `Session::agent`, frames
//! presented into an `Offscreen`, which is what `ui.screenshot` reads back.
//! The pixels are checked against the colours **as written in the file**,
//! so a swap inside the lowering, which both lowerings share, cannot
//! agree with itself.
//!
//! The two lowerings are held to each other here too
//! (`scripts/check_lss_coverage.sh`): the rules through `include_lss!` and
//! `lss::load`, each theme through `include_lss_theme!` and
//! `lss::load_theme`.

use fulgurite::display::Color;
use fulgurite::prelude::*;
use fulgurite::style::Palette;
use fulgurite::{include_lss, include_lss_theme};
use fulgurite_shell::program::{application, Program};
use fulgurite_shell::session::{Crashing, Local, Offscreen, Session};
use fulgurite_widgets::prelude::*;
use serde_json::Value;

const W: u32 = 240;
const H: u32 = 120;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("chip")]
    chip: Label,
}

#[derive(DeriveApp, Default)]
struct Themed {
    #[tree]
    ui: Ui,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "lss_theme.lss");
const THEMES: &[(&str, Palette)] = &[
    ("light", include_lss_theme!("lss_theme.lss", "light")),
    ("dark", include_lss_theme!("lss_theme.lss", "dark")),
    ("high-contrast", include_lss_theme!("lss_theme.lss", "high-contrast")),
    ("ocean", include_lss_theme!("lss_theme.lss", "ocean")),
    ("deep-ocean", include_lss_theme!("lss_theme.lss", "deep-ocean")),
];

fn program() -> Program<Themed> {
    application(|| {
        let mut t = Themed::default();
        t.ui.chip = Label::new("go");
        t
    })
    .size(W, H)
    .style(SHEET)
    .palettes(THEMES)
    .palette(THEMES[0].1)
    .page_from_palette()
}

fn ask(s: &mut Local<Themed, Crashing>, screen: &mut Offscreen, method: &str, params: &str) -> Value {
    let req = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":{params}}}"#);
    serde_json::from_str(&s.agent(&req, screen)).expect("the reply is JSON")
}

/// `(pixels exactly c inside #chip, the chip's area)`, and the colour of
/// the window's bottom-right pixel, which no node covers.
fn read(s: &mut Local<Themed, Crashing>, screen: &mut Offscreen, c: Color) -> (usize, usize, [u8; 3]) {
    let l = &ask(s, screen, "ui.getLayout", r##"{"selector":"#chip"}"##)["result"];
    let f = |v: &Value| v.as_f64().expect("a number") as u32;
    let (x0, y0) = (f(&l["pos"][0]), f(&l["pos"][1]));
    let (x1, y1) = ((x0 + f(&l["size"][0])).min(W), (y0 + f(&l["size"][1])).min(H));
    let (w, px) = (screen.canvas.width, &screen.canvas.pixels);
    let mut n = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * w + x) * 4) as usize;
            if px[i..i + 3] == [c.0, c.1, c.2] {
                n += 1;
            }
        }
    }
    let i = (((H - 1) * w + (W - 1)) * 4) as usize;
    (n, ((x1 - x0) * (y1 - y0)) as usize, [px[i], px[i + 1], px[i + 2]])
}

/// The colours `lss_theme.lss` writes, by theme: (page, the chip's accent).
fn written(name: &str) -> (Color, Color) {
    match name {
        "light" => (Palette::LIGHT.page, Color(0x2a, 0x6d, 0xf4, 0xff)),
        "dark" => (Color(0x10, 0x14, 0x18, 0xff), Color(0x5b, 0x8c, 0xff, 0xff)),
        "high-contrast" => (Palette::HIGH_CONTRAST.page, Color(0, 48, 160, 255)),
        // `extends dark` is the file's dark, so its page; its own accent.
        "ocean" => (Color(0x10, 0x14, 0x18, 0xff), Color(0x0f, 0x8b, 0xa0, 0xff)),
        // Its own page; the accent two themes up the chain.
        "deep-ocean" => (Color(0x00, 0x18, 0x20, 0xff), Color(0x0f, 0x8b, 0xa0, 0xff)),
        other => panic!("{other}"),
    }
}

#[test]
fn each_theme_is_the_palette_the_program_shows_after_set_palette() {
    let mut s = Local::from_program(program(), Crashing);
    let mut screen = Offscreen::for_session(W, H, &mut s);
    s.frame(0.0, W, H);
    for name in ["dark", "high-contrast", "ocean", "deep-ocean", "light"] {
        let r = ask(&mut s, &mut screen, "app.setPalette", &format!(r#"{{"name":"{name}"}}"#));
        assert_eq!(r["result"]["applied"], true, "{name}: {r}");
        s.frame(0.0, W, H);
        let _ = ask(&mut s, &mut screen, "ui.screenshot", "{}");
        let (page, accent) = written(name);
        let (n, area, corner) = read(&mut s, &mut screen, accent);
        println!("{name}: #chip {n} of {area} px in the written accent {accent:?}; bare page {corner:?}, written {page:?}");
        assert!(area > 0, "setup: #chip has no box");
        assert!(n * 2 > area, "{name}: the chip is not in the theme's accent ({n} of {area} px)");
        assert_eq!(corner, [page.0, page.1, page.2], "{name}: the cleared page is not the theme's");
        let shown = THEMES.iter().find(|(n, _)| *n == name).map(|(_, p)| *p);
        assert_eq!(Some(*s.host.palette()), shown, "{name}: the host's palette is not the theme");
    }
    let r = ask(&mut s, &mut screen, "app.setPalette", r#"{"name":"brand"}"#);
    println!("unknown: {r}");
    // The names are the program's, a theme of its own name among them.
    assert_eq!(
        r["error"]["data"]["known"],
        serde_json::json!(["light", "dark", "high-contrast", "ocean", "deep-ocean"]),
        "{r}"
    );
}

/// The page follows the palette only when the program says so: without
/// `page_from_palette`, a dark theme recolours the chip and leaves the
/// page the program's, which is the case §7.3 item 12 warned of.
#[test]
fn without_page_from_palette_the_page_stays_the_programs() {
    let p = application(|| {
        let mut t = Themed::default();
        t.ui.chip = Label::new("go");
        t
    })
    .size(W, H)
    .style(SHEET)
    .palettes(THEMES)
    .palette(THEMES[0].1);
    let mut s = Local::from_program(p, Crashing);
    let mut screen = Offscreen::for_session(W, H, &mut s);
    s.frame(0.0, W, H);
    let r = ask(&mut s, &mut screen, "app.setPalette", r#"{"name":"dark"}"#);
    assert_eq!(r["result"]["applied"], true, "{r}");
    s.frame(0.0, W, H);
    let (n, area, corner) = read(&mut s, &mut screen, written("dark").1);
    println!("dark without page_from_palette: chip {n} of {area}; page {corner:?}");
    assert!(n * 2 > area, "setup: the dark accent did not land");
    assert_ne!(corner, [0x10, 0x14, 0x18], "the page moved without `page_from_palette`");
}

#[test]
fn include_lss_theme_and_load_theme_agree_and_so_do_the_rules() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/lss_theme.lss");
    let read = fulgurite_shell::lss::load(path, None).expect("the sheet");
    assert_eq!(read, SHEET, "include_lss! and lss::load disagree on lss_theme.lss");
    for (name, compiled) in THEMES {
        let loaded = fulgurite_shell::lss::load_theme(path, name).expect(name);
        println!("{name}: accent {:?}", loaded.accent);
        assert_eq!(&loaded, compiled, "include_lss_theme! and lss::load_theme disagree on `{name}`");
    }
    // And the macro emits what a person would write by hand.
    use fulgurite::style::Role;
    assert_eq!(
        THEMES[1].1,
        Palette::DARK
            .with(Role::Page, Color(0x10, 0x14, 0x18, 0xff))
            .with(Role::Accent, Color(0x5b, 0x8c, 0xff, 0xff))
            .with(Role::OnAccent, Color(0x0a, 0x0e, 0x18, 0xff)),
        "`@theme dark` is not Palette::DARK with its three roles"
    );
    // A theme starts from the core palette of its name.
    assert_eq!(THEMES[1].1.surface, Palette::DARK.surface, "the dark theme did not start from Palette::DARK");
    assert_eq!(THEMES[2].1.text, Palette::HIGH_CONTRAST.text);
    // A theme of its own name, two deep: the core dark, then the file's
    // dark, then ocean, then deep-ocean, by hand.
    let deep = THEMES.iter().find(|(n, _)| *n == "deep-ocean").expect("deep-ocean").1;
    assert_eq!(
        deep,
        Palette::DARK
            .with(Role::Page, Color(0x00, 0x18, 0x20, 0xff))
            .with(Role::Accent, Color(0x0f, 0x8b, 0xa0, 0xff))
            .with(Role::OnAccent, Color(0xe0, 0xfb, 0xff, 0xff)),
        "`@theme deep-ocean extends ocean` is not its chain's roles over Palette::DARK"
    );
    let ocean = THEMES.iter().find(|(n, _)| *n == "ocean").expect("ocean").1;
    assert_eq!(ocean.page, Color(0x10, 0x14, 0x18, 0xff), "`extends dark` did not start from the file's dark");
    assert_eq!(ocean.on_accent, Color(0x0a, 0x0e, 0x18, 0xff), "ocean lost the file's dark's on-accent");
    let e = fulgurite_shell::lss::load_theme(path, "brand").expect_err("no such theme");
    assert!(
        e.messages[0].contains(
            "no `@theme brand`: the file has `light`, `dark`, `high-contrast`, `ocean`, `deep-ocean`"
        ),
        "{e}"
    );
}

/// The core palettes the lowering knows (`fulgurite_lss::lower::Base`) are
/// the core's (`Palette::NAMED`), name for name and value for value: an
/// empty theme of each name is that palette.
#[test]
fn the_lowerings_core_palettes_are_palette_named() {
    use fulgurite_lss::lower::Base;
    assert_eq!(Palette::NAMED.len(), Base::ALL.len(), "a core palette the lowering cannot start from");
    for b in Base::ALL {
        let named = Palette::NAMED.iter().find(|(n, _)| *n == b.name()).map(|(_, p)| *p);
        let src = format!("@theme {} {{ }}", b.name());
        let name = b.name();
        let loaded = fulgurite_shell::lss::load_theme_str("t.lss", &src, name).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(Some(loaded), named, "`@theme {}` does not start from Palette::NAMED's", b.name());
    }
}
