//! M63/T63.4: opacity on the software renderer — every command kind at
//! half alpha in pixels, the double blend of overlapping children pinned,
//! and an ancestor's opacity reaching the screen through retention
//! (`docs/plan-style-capabilities.md` T63.4's design record).
//!
//! `crates/fulgurite/tests/overlay.rs` holds the stream: `Faded` changes
//! every command's alpha and nothing else. This holds what the canvas
//! draws from that stream, and what a partial repaint leaves behind.

use fulgurite::display::{Color, DisplayList, Faded, GradShape, ImageId, ImageSource, Material, PathEl, PathPaint, Painter, Scene, Stops};
use fulgurite::retain::Damage;
use fulgurite::style::{Edges, Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Point, Renderer, StaticTree};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Fixed;

const W: u32 = 120;
const H: u32 = 80;
const WHITE: Color = Color(255, 255, 255, 255);

/// A grey 8x8 image, so its tint's alpha is all an image can show.
struct Grey(Vec<u8>);

impl ImageSource for Grey {
    fn image(&self, id: ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        (id == ImageId(3)).then_some((8, 8, &self.0[..]))
    }
}

/// How much `c` darkened its white page: the sum over pixels and the
/// three channels of `255 - value`.
fn ink(c: &Canvas) -> u64 {
    c.pixels.chunks(4).map(|p| p[..3].iter().map(|&v| 255 - v as u64).sum::<u64>()).sum()
}

fn draw(paint: &dyn Fn(&mut dyn Painter), fade: Option<u8>) -> Canvas {
    let mut list = DisplayList::new();
    match fade {
        Some(f) => paint(&mut Faded::new(&mut list, f)),
        None => paint(&mut list),
    }
    let mut c = Canvas::new(W, H);
    c.images = Some(Box::new(Grey([90, 90, 90, 255].iter().copied().cycle().take(8 * 8 * 4).collect())));
    c.clear(WHITE);
    c.render_scene(Scene::whole(&list, W, H));
    c
}

/// **Every drawing command at `opacity: 0.5` inks half of what it inks
/// opaque**, within 1.5% — the blend's own rounding, on a white page.
/// The glass panel is the one kind held to *unchanged* (a backdrop filter
/// is not a colour), and printed.
///
/// *Injection*: `Faded::c` returning the colour unchanged — every row
/// inks its opaque amount, ratio 1.00.
#[test]
fn every_command_kind_inks_half_at_half_opacity() {
    type Paint = Box<dyn Fn(&mut dyn Painter)>;
    let black = Color(0, 0, 0, 255);
    let cases: Vec<(&str, Paint)> = vec![
        ("rect", Box::new(move |p| p.rect([10.0, 10.0, 60.0, 50.0], black))),
        ("rounded_rect", Box::new(move |p| p.rounded_rect([10.0, 10.0, 60.0, 50.0], black, 8.0))),
        ("stroked_rect", Box::new(move |p| p.stroked_rect([10.0, 10.0, 60.0, 50.0], black, 4.0, 3.0))),
        ("shadow", Box::new(move |p| p.shadow([30.0, 20.0, 80.0, 50.0], 4.0, 8.0, None, black))),
        ("line", Box::new(move |p| p.line(Point { x: 10.0, y: 10.0 }, Point { x: 100.0, y: 70.0 }, 3.0, black))),
        (
            "gradient",
            Box::new(move |p| p.gradient([10.0, 10.0, 90.0, 60.0], Stops::two(black, Color(0, 0, 200, 255)), GradShape::Linear { angle: 0.0 }, 4.0)),
        ),
        ("image", Box::new(|p| p.image([10.0, 10.0, 58.0, 58.0], ImageId(3), WHITE, 0))),
        (
            "path",
            Box::new(move |p| {
                p.path(
                    &[PathEl::Move(Point { x: 10.0, y: 70.0 }), PathEl::Line(Point { x: 60.0, y: 10.0 }), PathEl::Line(Point { x: 100.0, y: 70.0 }), PathEl::Close],
                    [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
                    PathPaint { fill: black, stroke: Color(0, 0, 0, 0), width: 0.0 },
                )
            }),
        ),
        ("text", Box::new(move |p| p.text([4.0, 4.0, 116.0, 76.0], "MMMM WWWW", 24.0, black))),
    ];
    let half = fulgurite::style::fade_of_ratio(0.5);
    for (kind, paint) in &cases {
        let (full, faded) = (ink(&draw(paint.as_ref(), None)), ink(&draw(paint.as_ref(), Some(half))));
        let ratio = faded as f64 / full as f64;
        println!("{kind:<13} inks {full} opaque, {faded} at 0.5: {ratio:.4} (want 0.5 ± 0.015)");
        assert!(full > 1000, "setup: {kind} inked {full}, nearly nothing");
        assert!((ratio - 0.5).abs() <= 0.015, "{kind} at opacity 0.5 inked {ratio:.4} of its opaque amount, not half");
    }
    // The backdrop is painted outside the wrapper, so only the panel is
    // faded: a blur of a faded backdrop would change for that reason alone.
    let glass = |fade: Option<u8>| {
        let mut list = DisplayList::new();
        list.rect([0.0, 0.0, 120.0, 40.0], Color(0, 0, 0, 255));
        let panel = |p: &mut dyn Painter| p.glass([20.0, 20.0, 100.0, 60.0], 6.0, Material::FROSTED);
        match fade {
            Some(f) => panel(&mut Faded::new(&mut list, f)),
            None => panel(&mut list),
        }
        let mut c = Canvas::new(W, H);
        c.clear(WHITE);
        c.render_scene(Scene::whole(&list, W, H));
        c.pixels
    };
    let (full, faded) = (glass(None), glass(Some(half)));
    let moved = full.chunks(4).zip(faded.chunks(4)).filter(|(a, b)| a != b).count();
    let same = moved == 0;
    println!("glass panel at 0.5: {moved} pixels differ from opaque (want 0: a backdrop filter is not faded)");
    assert!(same, "the glass panel changed under an opacity, which `Faded` documents it does not");
}

/// **Overlapping children double-blend, in pixels** — §2.1's known
/// difference, pinned so a later layer (M64) shows as a change. A white
/// card at 0.5 holding a red box at 0.5, over black: the box's pixels are
/// 0.5 red + 0.25 white + 0.25 black, where a layer would give 0.5 red +
/// 0.5 black.
#[test]
fn overlapping_children_double_blend_in_pixels() {
    let half = fulgurite::style::fade_of_ratio(0.5);
    let mut list = DisplayList::new();
    list.rect([0.0, 0.0, W as f32, H as f32], Color(0, 0, 0, 255));
    {
        let mut f = Faded::new(&mut list, half);
        f.rect([10.0, 10.0, 100.0, 70.0], WHITE);
        f.rect([30.0, 20.0, 80.0, 60.0], Color(255, 0, 0, 255));
    }
    let mut c = Canvas::new(W, H);
    c.render_scene(Scene::whole(&list, W, H));
    let at = ((40 * W + 50) * 4) as usize;
    let px = [c.pixels[at], c.pixels[at + 1], c.pixels[at + 2]];
    // In linear light the canvas blends; the pin is the measured pixel,
    // and the layer's answer is what the green channel would be: 0.
    println!("the red box's pixel: {px:?} (a layer would leave green and blue at 0)");
    assert!(px[1] > 40 && px[2] > 40, "the card did not show through the box: {px:?} is a layer's answer");
    assert!(px[0] > px[1] + 40, "setup: the box's red is not in the pixel: {px:?}");
}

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
    #[widget_id("other")]
    other: Fixed,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const BG: Color = Color(236, 238, 242, 255);

fn sheet(box_opacity: Option<f32>) -> Vec<Rule> {
    let mut s = vec![
        Rule::new(Selector::Kind("Ui"), Patch::new().background(BG).padding(Edges::all(10.0)).width(Length::FILL).height(Length::FILL)),
        Rule::new(Selector::Id("panel"), Patch::new().color(Color(20, 40, 160, 255))),
        Rule::new(Selector::Id("other"), Patch::new().color(Color(160, 40, 20, 255))),
    ];
    if let Some(v) = box_opacity {
        s.push(Rule::new(Selector::Id("box"), Patch::new().opacity(v)));
    }
    s
}

/// **An ancestor's opacity reaches the screen through retention**: the
/// box is restyled alone (`Host::restyle_subtree`, which marks its
/// subtree under the default `Boundaries`), its child's state does not
/// move, and the partial repaint the damage asks for is byte-identical to
/// a full one — narrower than the window, so the damage itself was used.
///
/// *Injection*: `Recording::rect` signing its colour without the alpha —
/// what retention would see if the wrapper sat *below* it — reports no
/// damage, and the partial repaint keeps every pixel of the opaque box.
#[test]
fn an_ancestors_opacity_reaches_the_screen_through_retention() {
    let mut host: Host<App> = Host::new(App::default(), W, H);
    host.app.ui.panel.f = Fixed { w: 40.0, h: 30.0 };
    host.app.ui.other = Fixed { w: 40.0, h: 20.0 };
    host.set_stylesheet(&sheet(None));
    host.pump();
    let (mut oracle, mut incremental) = (Canvas::new(W, H), Canvas::new(W, H));
    for c in [&mut oracle, &mut incremental] {
        c.clear(BG);
        host.render(c);
    }
    host.take_damage_for_age(1);
    let before = oracle.pixels.clone();

    assert!(host.restyle_subtree(&sheet(Some(0.5)), "box"), "setup: #box matched nothing");
    host.pump();
    oracle.clear(BG);
    host.render(&mut oracle);
    let d = host.take_damage_for_age(1);
    let regions: Vec<_> = d.regions([0.0, 0.0, W as f32, H as f32]).collect();
    println!("damage after the box's opacity: {regions:?}");
    match d {
        // Nothing repainted: what a retention that missed the change asks.
        Damage::None => {}
        Damage::Regions(_) => {
            for r in &regions {
                incremental.clear_within(*r, BG);
                incremental.render_within(&host.list, *r);
            }
        }
        Damage::All => panic!("setup: the restyle damaged the whole window, so retention's damage was never tested"),
    }
    let area: f32 = regions.iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum();
    let changed = before.chunks(4).zip(oracle.pixels.chunks(4)).filter(|(a, b)| a != b).count();
    let differ = oracle.pixels.chunks(4).zip(incremental.pixels.chunks(4)).filter(|(a, b)| a != b).count();
    println!("{changed} pixels changed on screen; damage {area} px² of {}; {differ} differ partial against full", W * H);
    // **Stored and not applied without the opt-in `opacity`**: the frame
    // is the opaque one, pixel for pixel. `dev-shape` runs the other leg.
    if !fulgurite::ops::HONOURS_OPACITY {
        println!("opacity is not applied in this build: {changed} pixels changed (want 0)");
        assert_eq!(changed, 0, "a build without `opacity` painted an opacity");
        assert_eq!(differ, 0);
        return;
    }
    assert!(changed >= 40 * 30 - 4, "setup: the faded child changed only {changed} pixels");
    assert_eq!(differ, 0, "the partial repaint left {differ} pixels of the unfaded subtree behind");
    assert!(area < 0.8 * (W * H) as f32, "setup: the damage covered the window, so its extent was never tested");
}
