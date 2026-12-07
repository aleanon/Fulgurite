//! **`@media` in `.lss`** — M64/T64.7 (`docs/plan-lss-parity.md`).
//!
//! A media block is a sheet the host includes or not: `include_lss_media!`
//! emits each block's queries and rules, and a host composes the rules of
//! the blocks that match its window (logical width and height, scale, the
//! theme the last `Event::Theme` reported) with its sheet into one sorted
//! sheet, **only when the set that matches changes**, and re-cascades the
//! tree once. Through a `Host`, under both strategies, every frame's
//! style read (the shadow oracle re-lays out with the frame's own styles,
//! so it cannot see a stale cascade; `tests/shadow.rs` runs it as well):
//!
//! - crossing a breakpoint restyles on that frame, by a resize, by a scale
//!   change, and by a theme event;
//! - a resize that crosses none cascades **zero** nodes (counted,
//!   `Host::sheet_cascades`; `tests/alloc_gate.rs` holds it to zero
//!   allocations), nor does a theme event that changes nothing;
//! - a media rule of equal specificity, later, wins; one less specific than
//!   a top-level rule loses to it (the composed sheet is sorted);
//! - a block inside `@sheet` composes with the sheet `Program::style_by`
//!   chose;
//! - `include_lss_media!` and `lss::load_media_str` lower the same blocks,
//!   and `include_lss!` and `lss::load` the same rules.

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::retain::Incremental;
use fulgurite::style::{Media, Rule};
use fulgurite::{include_lss, include_lss_media, App as DeriveApp, Color, Event, StaticTree, Widget};
use fulgurite_shell::{lss, Host};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    #[widget_id("note")]
    note: Label,
}

#[derive(DeriveApp, Default)]
struct MediaApp {
    #[tree]
    ui: Ui,
    calm: bool,
}

const SHEET: &[Rule] = include_lss!(Ui, "lss_media.lss");
const CALM: &[Rule] = include_lss!(Ui, "lss_media.lss", calm);
const MEDIA: &[Media] = include_lss_media!(Ui, "lss_media.lss");
const CALM_MEDIA: &[Media] = include_lss_media!(Ui, "lss_media.lss", calm);

const T1: Color = Color(0x11, 0x11, 0x11, 255);
const T2: Color = Color(0x22, 0x22, 0x22, 255);
const T5: Color = Color(0x55, 0x55, 0x55, 255);
const N3: Color = Color(0x33, 0x33, 0x33, 255);
const N4: Color = Color(0x44, 0x44, 0x44, 255);
const N8: Color = Color(0x88, 0x88, 0x88, 255);

fn path() -> String {
    format!("{}/tests/lss_media.lss", env!("CARGO_MANIFEST_DIR"))
}

fn at(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid)
}

/// `(#title's colour and font size, #note's colour)`, as the frame just
/// painted them and as the cascade left them: both are read, because the
/// oracle cannot tell a stale style from a fresh one.
fn read<I: Invalidation>(h: &Host<MediaApp, Incremental, I>) -> (Color, f32, Color) {
    let (t, n) = (at("title"), at("note"));
    assert_eq!(h.states[t].fg, h.styles[t].color, "the frame painted another colour than the cascade left");
    assert_eq!(h.states[n].fg, h.styles[n].color, "the frame painted another colour than the cascade left");
    (h.states[t].fg, h.states[t].font_size, h.states[n].fg)
}

fn session<I: Invalidation + Default>(strategy: &str) {
    let nodes = <Ui as Widget>::SUB_TABLE.len() as u64;
    let mut h: Host<MediaApp, Incremental, I> = Host::new(MediaApp::default(), 500, 300);
    h.set_media(MEDIA);
    h.set_stylesheet(SHEET);
    h.pump();
    assert_eq!(read(&h), (T1, 14.0, N3), "{strategy}: setup: 500 x 300 matches no block");
    // Each step: what it does, whether it crosses, and what the frame
    // after it must paint.
    let step = |h: &mut Host<MediaApp, Incremental, I>, what: &str, crosses: bool, want: (Color, f32, Color)| {
        let before = h.sheet_cascades();
        match what.split_whitespace().collect::<Vec<_>>()[..] {
            ["theme", "dark"] => h.post(Event::Theme { dark: true }),
            ["theme", "light"] => h.post(Event::Theme { dark: false }),
            ["scale", s, ..] => h.set_scale(s.parse().expect("a scale")),
            ["resize", w, "x", ht, ..] => h.resize(w.parse().expect("a width"), ht.parse().expect("a height")),
            _ => unreachable!("{what}"),
        }
        h.pump();
        let d = (h.sheet_cascades().sheets - before.sheets, h.sheet_cascades().nodes - before.nodes);
        let got = read(h);
        println!("{strategy}: {what}: viewport {:?}, cascaded {d:?} (sheets, nodes) of {nodes}, painted {got:?}", h.viewport());
        let want_d = if crosses { (1, nodes) } else { (0, 0) };
        assert_eq!(d, want_d, "{strategy}: {what}: cascaded {} nodes, crossing {crosses} (K64.5)", d.1);
        assert_eq!(got, want, "{strategy}: {what}: the frame did not paint the blocks that match");
    };
    step(&mut h, "resize 550 x 300 (no breakpoint)", false, (T1, 14.0, N3));
    step(&mut h, "resize 700 x 300 (min-width 600)", true, (T2, 14.0, N3));
    step(&mut h, "resize 800 x 290 (no breakpoint)", false, (T2, 14.0, N3));
    // `label`, less specific than `#title`, loses to it; `#note` is the
    // block's control.
    step(&mut h, "resize 390 x 290 (max-width 400)", true, (T1, 14.0, N8));
    step(&mut h, "resize 390 x 280 (no breakpoint)", false, (T1, 14.0, N8));
    step(&mut h, "resize 700 x 300 (back over 600)", true, (T2, 14.0, N3));
    step(&mut h, "theme dark", true, (T2, 20.0, N3));
    step(&mut h, "theme dark", false, (T2, 20.0, N3));
    // Twice the scale, the same physical size: 350 logical px wide, and
    // `min-resolution: 1dppx` still holds.
    step(&mut h, "scale 2 (350 x 150 logical)", true, (T1, 20.0, N8));
    step(&mut h, "theme light", true, (T1, 14.0, N8));
}

#[test]
fn crossing_a_breakpoint_restyles_on_its_frame_and_none_crossed_cascades_nothing() {
    session::<Boundaries<16>>("Boundaries");
    session::<Everything>("Everything");
}

/// A block inside `@sheet calm` is that sheet's: composed with it when
/// `style_by`'s key chooses it, after the top level's blocks, and absent
/// otherwise.
#[test]
fn a_block_inside_a_sheet_composes_with_the_sheet_style_by_chose() {
    use fulgurite_shell::program::application;
    let p = application(MediaApp::default)
        .size(700, 300)
        .style_by(|a: &MediaApp| a.calm, |calm| if calm { CALM.to_vec() } else { SHEET.to_vec() })
        .media(|a: &MediaApp| if a.calm { CALM_MEDIA } else { MEDIA });
    let mut h = p.host::<Incremental, Boundaries<16>>();
    let (t, n) = (at("title"), at("note"));
    for calm in [false, true, false] {
        h.app.calm = calm;
        h.pump();
        let got = (h.states[t].fg, h.states[n].fg);
        println!("calm {calm}: #title {:?}, #note {:?}", got.0, got.1);
        let want = if calm { (T5, N4) } else { (T2, N3) };
        assert_eq!(got, want, "calm {calm}: `@sheet calm`'s media block did not follow the sheet chosen");
    }
}

#[test]
fn include_lss_media_and_load_agree() {
    let src = std::fs::read_to_string(path()).expect("lss_media.lss");
    for (block, compiled, rules) in [(None, MEDIA, SHEET), (Some("calm"), CALM_MEDIA, CALM)] {
        let read = lss::load_media_str("lss_media.lss", &src, block).expect("lss_media.lss");
        println!("{block:?}: {} blocks, {:?} queries each", read.len(), read.iter().map(|m| m.any.len()).collect::<Vec<_>>());
        assert_eq!(read.len(), compiled.len(), "{block:?}: the readers found other blocks");
        for (k, (r, c)) in read.iter().zip(compiled).enumerate() {
            assert!(r == c, "{block:?}: block {k}: load {r:?}, include_lss_media! {c:?}");
        }
        assert_eq!(rules, &lss::load(path(), block).expect("lss_media.lss")[..], "{block:?}: the top-level rules");
    }
    // M98/T98.18 (R-m-core-style-lss-3): both lowerings map the scheme by
    // hand, so an arm no block reaches is compared by nothing; the sheet
    // names every scheme a query can spell (`any` is the absence of one).
    let read = lss::load_media_str("lss_media.lss", &src, None).expect("lss_media.lss");
    let lowered = fulgurite_lss::compile(&src).expect("lss_media.lss");
    let named: Vec<_> = lowered.select_media(None).expect("top level").iter().flat_map(|m| m.any.iter().map(|q| q.scheme)).collect();
    for s in fulgurite_lss::lower::Scheme::ALL.iter().filter(|s| **s != fulgurite_lss::lower::Scheme::Any) {
        assert!(named.contains(s), "lss_media.lss names no `prefers-color-scheme: {}`, so its arm is compared by nothing", s.keyword());
    }
    println!("schemes named: {named:?}; blocks read {}", read.len());
}
