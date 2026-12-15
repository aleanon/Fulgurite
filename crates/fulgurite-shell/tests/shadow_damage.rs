//! **A shadow's damage covers where the shadow was drawn** — M57/A14
//! (`docs/plan-widget-fixes.md`).
//!
//! A shadow is drawn dropped by a third of its spread, like light from
//! above, and retention damaged the *undropped* rect inflated by the
//! spread. So the lowest few rows of every shadow lay outside its damage,
//! and a shadowed box that shrank left them on screen: the audit's
//! Combobox, filtering 6 → 2 → 0 rows, kept grey lines where the list's
//! shadow had been (`docs/widget-audit.md`, Combobox).
//!
//! Partial repaint against full repaint, byte for byte, as
//! `tests/damage_oracle.rs` does for text.
//!
//! **M63/T63.6 extends it to a shadow the style moves and colours**
//! (`docs/plan-style-capabilities.md`): the ink lands where the offset
//! says, within half a pixel, and in the colour the style chose; the
//! damage of a moved shadow covers the offset, so a shrinking box with an
//! offset shadow leaves nothing behind either; and a shadow that changes
//! only its colour or its offset re-signs, so retention repaints it.

use fulgurite::retain::Damage;
use fulgurite::style::{Edges, Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Color, StaticTree};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Fixed;

const W: u32 = 240;
const H: u32 = 240;
const BG: Color = Color(236, 238, 242, 255);

/// A container draws the shadow: `Fixed` paints none at all, which the
/// second draft found by printing its damage — exactly the box.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Panel {
    #[widget_id("panel")]
    f: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("box")]
    panel: Panel,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

/// Styled once: a stylesheet change resets retention and repaints the
/// whole window, which tests nothing about one shadow. The box shrinks by
/// its own field instead.
fn sheet() -> Vec<Rule> {
    sheet_with(Patch::new())
}

/// [`sheet`], with `more` applied to the box's rule after its own.
fn sheet_with(more: Patch) -> Vec<Rule> {
    vec![
        // **The container fills the window**, so its own background never
        // changes size. The first draft let it shrink with the panel, and
        // the container's repaint covered the whole old shadow: the
        // injection that restores the old damage left it green, with the
        // damage printed as the full width of the window.
        Rule::new(
            Selector::Kind("Ui"),
            Patch::new().background(BG).padding(Edges::all(30.0)).width(Length::FILL).height(Length::FILL),
        ),
        Rule::new(
            Selector::Id("box"),
            Patch::new()
                .background(Color(255, 255, 255, 255))
                .radius(10.0)
                .shadow(12.0),
        ),
        Rule::new(Selector::Id("box"), more),
    ]
}

fn full(h: &Host<App>, c: &mut Canvas) {
    c.clear(BG);
    h.render(c);
}

#[test]
fn a_shrinking_shadow_leaves_nothing_behind() {
    shrink_and_compare("the drop", sheet());
}

/// **M63/T63.6: the same with the shadow offset up and to the left of
/// where the drop would put it, and coloured.** Offset by (-20, 24) with
/// a 12 px spread, the ink reaches 20 px left of and 24 px below the box,
/// which the drop (4.2 px down) never did: damage computed without the
/// offset leaves the old shadow's lowest rows and its left edge behind.
#[test]
fn a_shrinking_offset_shadow_leaves_nothing_behind() {
    shrink_and_compare("offset (-20, 24)", sheet_with(Patch::new().shadow_offset(-20.0, 24.0).shadow_color(Color(120, 0, 160, 140))));
}

fn shrink_and_compare(what: &str, sheet: Vec<Rule>) {
    println!("{what}:");
    let mut host: Host<App> = Host::new(App::default(), W, H);
    host.app.ui.panel.f = Fixed { w: 150.0, h: 160.0 };
    host.set_stylesheet(&sheet);
    host.pump();
    let (mut oracle, mut incremental) = (Canvas::new(W, H), Canvas::new(W, H));
    full(&host, &mut oracle);
    full(&host, &mut incremental);
    host.take_damage_for_age(1);

    let mut partial = 0;
    let mut narrow = false;
    for h in [120.0, 80.0, 40.0] {
        host.app.ui.panel.f.h = h;
        assert!(host.invalidate("panel"));
        host.pump();
        full(&host, &mut oracle);
        match host.take_damage_for_age(1) {
            Damage::None => {}
            Damage::All => full(&host, &mut incremental),
            d @ Damage::Regions(_) => {
                partial += 1;
                let rs: Vec<_> = d.regions([0.0, 0.0, W as f32, H as f32]).collect();
                println!("  regions {rs:?}");
                narrow |= rs.iter().all(|r| (r[2] - r[0]) * (r[3] - r[1]) < 0.8 * (W * H) as f32);
                for r in d.regions([0.0, 0.0, W as f32, H as f32]) {
                    incremental.clear_within(r, BG);
                    incremental.render_within(&host.list, r);
                }
            }
        }
        let differ = oracle.pixels.chunks(4).zip(incremental.pixels.chunks(4)).filter(|(a, b)| a != b).count();
        println!("height {h}: {differ} pixels differ between the partial and the full repaint");
        assert_eq!(differ, 0, "height {h}: the old shadow was left behind");
    }
    assert!(partial >= 2, "setup: only {partial} steps repainted partially, so nothing was tested");
    assert!(narrow, "setup: every partial repaint covered the whole window, so the shadow's own damage was never tested");
}

/// The darkness-weighted centroid of the shadow's **falloff** a render
/// inked over the page, and how much ink that was: each pixel weighs by
/// how far it is from `BG`, summed over the three channels, and a pixel at
/// the shadow's full strength weighs nothing.
///
/// **Why not every inked pixel** (M102/T102.9): the shadow is full
/// strength inside its rect wherever its caster does not cover it, and the
/// caster stays where the box is while the offset moves the shadow, so the
/// full-strength band grows with the offset and is not a translation of
/// the one at (0, 0). Outside the shadow's rect, the falloff depends on
/// the shadow's rect alone, so it moves exactly by the offset; it is every
/// pixel lighter than the darkest.
fn ink_centroid(c: &Canvas) -> ((f64, f64), f64) {
    let ink = |px: &[u8]| -> f64 { (0..3).map(|j| (px[j] as f64 - [BG.0, BG.1, BG.2][j] as f64).abs()).sum() };
    let full = c.pixels.chunks(4).map(ink).fold(0.0f64, f64::max);
    let (mut sx, mut sy, mut sw) = (0.0f64, 0.0f64, 0.0f64);
    for (k, px) in c.pixels.chunks(4).enumerate() {
        let w = ink(px);
        let w = if w >= full { 0.0 } else { w };
        let (x, y) = ((k as u32 % W) as f64 + 0.5, (k as u32 / W) as f64 + 0.5);
        sx += w * x;
        sy += w * y;
        sw += w;
    }
    ((sx / sw, sy / sw), sw)
}

/// One frame of the box with `more` on its rule and **no fill of its
/// own**, its `Fixed` (which fills its box in its text colour) made
/// transparent too, so what it inks is the shadow alone. The renderer
/// skips the shadow's interior where the box would cover it, and since
/// M102/T102.9 fills the rest at full strength ([`ink_centroid`] reads the
/// falloff outside it, which a move of the rect moves all of).
fn shadow_alone(more: Patch) -> Canvas {
    let mut host: Host<App> = Host::new(App::default(), W, H);
    host.app.ui.panel.f = Fixed { w: 100.0, h: 80.0 };
    let mut sheet = sheet_with(more.background(Color(0, 0, 0, 0)));
    sheet.push(Rule::new(Selector::Id("panel"), Patch::new().color(Color(0, 0, 0, 0))));
    host.set_stylesheet(&sheet);
    host.pump();
    let mut c = Canvas::new(W, H);
    full(&host, &mut c);
    c
}

/// **The shadow's ink moves by the offset the style gives, within half a
/// pixel, and is the colour the style gives** — M63/T63.6's paint gate.
///
/// Measured against the same shadow at offset (0, 0), so the falloff and
/// the corners cancel and what is left is the move. The bound is the
/// plan's ±0.5 px, printed beside each axis. The colour is read as the
/// ink's mean red-over-green: the default 30% black inks grey (≈ 0), and a
/// red shadow inks red.
#[test]
fn an_offset_shadow_inks_where_its_offset_says_in_its_colour() {
    let red = Color(220, 20, 20, 160);
    let base = shadow_alone(Patch::new().shadow_offset(0.0, 0.0).shadow_color(red));
    let ((x0, y0), w0) = ink_centroid(&base);
    assert!(w0 > 1e5, "setup: the shadow at (0, 0) inked {w0:.0}, so there is nothing to move");
    for (dx, dy) in [(14.0f64, -9.0f64), (-16.0, 20.0), (0.0, 7.0)] {
        let moved = shadow_alone(Patch::new().shadow_offset(dx as f32, dy as f32).shadow_color(red));
        let ((x1, y1), w1) = ink_centroid(&moved);
        let (ex, ey) = ((x1 - x0) - dx, (y1 - y0) - dy);
        println!(
            "offset ({dx}, {dy}): ink moved ({:.3}, {:.3}), off by ({ex:+.3}, {ey:+.3}) px (bound ±0.5); ink {w1:.0} against {w0:.0}",
            x1 - x0,
            y1 - y0
        );
        assert!(ex.abs() <= 0.5 && ey.abs() <= 0.5, "offset ({dx}, {dy}): the ink moved by ({:.3}, {:.3})", x1 - x0, y1 - y0);
    }
    let hue = |c: &Canvas| {
        let (mut d, mut n) = (0.0f64, 0.0f64);
        for px in c.pixels.chunks(4) {
            if (px[0], px[1], px[2]) != (BG.0, BG.1, BG.2) {
                d += px[0] as f64 - px[1] as f64;
                n += 1.0;
            }
        }
        d / n.max(1.0)
    };
    let grey = shadow_alone(Patch::new().shadow_offset(0.0, 0.0));
    let (r, g) = (hue(&base), hue(&grey));
    println!("ink red over green: red shadow {r:.1}, default shadow {g:.1} (the page's own is {})", BG.0 as i32 - BG.1 as i32);
    assert!(r > 20.0 && g.abs() < 5.0, "the shadow does not ink in its style's colour: red {r:.1}, default {g:.1}");
}

/// **A shadow that changes only its colour, or only its offset, is
/// repainted** — M63/T63.6. Retention signs each command; before the
/// style chose a shadow's look it was always the same 30% black at the
/// same drop, so the colour was never folded in, and a re-coloured shadow
/// would sign as clean and keep its old pixels.
#[test]
fn a_shadow_re_signs_when_only_its_colour_or_offset_changes() {
    use fulgurite::desc::Point;
    use fulgurite::display::{DisplayList, Painter};
    use fulgurite::retain::{Incremental, Recording, Retention};
    let rect = [40.0, 40.0, 120.0, 100.0];
    let frame = |ret: &mut Incremental, offset: Option<Point>, color: Color| {
        let mut list = DisplayList::new();
        Recording::new(&mut list, ret).shadow(rect, 6.0, 10.0, offset, color);
        assert_eq!(list.cmds.len(), 1, "setup: the shadow recorded nothing");
        ret.finish()
    };
    let mut ret = Incremental::default();
    let grey = fulgurite::display::SHADOW_COLOR;
    frame(&mut ret, None, grey);
    let same = frame(&mut ret, None, grey);
    println!("the same shadow again: {same:?}");
    assert!(matches!(same, Damage::None), "setup: an unchanged shadow damaged {same:?}");
    for (what, offset, color) in [
        ("its colour", None, Color(200, 0, 0, 80)),
        ("its offset", Some(Point { x: 0.0, y: 4.0 }), Color(200, 0, 0, 80)),
        ("back to the drop", None, Color(200, 0, 0, 80)),
    ] {
        let d = frame(&mut ret, offset, color);
        println!("{what} changed: {d:?}");
        assert!(!matches!(d, Damage::None), "a shadow that changed {what} was not repainted");
    }
}
