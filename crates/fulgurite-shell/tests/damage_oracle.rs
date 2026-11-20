//! M8b's gate: a partial redraw is pixel-identical to a full one.
//!
//! `Rebuild` is the oracle. For every step of a driven session, the
//! frame produced by clearing the whole surface and rendering the whole
//! list must equal the frame produced by clearing only the damage rect
//! and rendering within it, on top of the previous frame. Any
//! disagreement is a stale pixel a user would see and no headless test
//! that renders fully would ever catch.
//!
//! This is the test a cargo feature could not have expressed — both
//! retentions have to be alive in one process (`docs/plan-architecture-
//! v2.md` T8b.0).

use fulgurite_widgets::ops::{Button, Label, Spacer};
use fulgurite::retain::Damage;
use fulgurite::style::{Edges, Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Color, StaticTree};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;

const W: u32 = 300;
const H: u32 = 220;
const BG: Color = Color(18, 22, 32, 255);

#[derive(StaticTree, Default)]
#[widget(row, spacing = 8.0)]
struct Bar {
    #[widget_id("dec")]
    dec: Button<Counter, String>,
    gap: Spacer,
    #[widget_id("inc")]
    inc: Button<Counter, String>,
}

/// A card: background, radius and a shadow, so the classes that make
/// damage interesting — a shadow whose ink reaches past its rect, a
/// rounded fill, text — are all exercised.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 6.0)]
struct Card {
    #[widget_id("title")]
    title: Label,
    #[widget_id("value")]
    value: Label<String>,
    bar: Bar,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    top: Spacer,
    card: Card,
    bottom: Spacer,
}

#[derive(DeriveApp, Default)]
struct Counter {
    #[tree]
    ui: Ui,
    #[bind(ui.card.value, "{}")]
    count: i64,
}

fn sheet() -> Vec<Rule> {
    vec![
        Rule::new(
            Selector::Kind("Ui"),
            Patch::new().background(BG).padding(Edges::all(10.0)).align(fulgurite::style::Align::Center),
        ),
        Rule::new(
            Selector::Kind("Card"),
            Patch::new()
                .background(Color(30, 38, 54, 255))
                .radius(14.0)
                .shadow(12.0)
                .padding(Edges::all(12.0))
                .width(Length::Fixed(200.0)),
        ),
        Rule::new(Selector::Id("value"), Patch::new().font_size(34.0).font_weight(800.0)),
        Rule::new(
            Selector::Kind("Button"),
            Patch::new().background(Color(70, 100, 220, 255)).radius(8.0).padding(Edges::all(8.0)),
        ),
        Rule::new(Selector::Kind("Bar"), Patch::new().width(Length::FILL)),
    ]
}

fn app() -> Counter {
    let mut c = Counter::default();
    c.ui.card.title.set("tally");
    c.ui.card.bar.dec.label = "-1".into();
    c.ui.card.bar.dec.on_click = Some(|c: &mut Counter, _| c.count -= 1);
    c.ui.card.bar.inc.label = "+1".into();
    c.ui.card.bar.inc.on_click = Some(|c: &mut Counter, _| c.count += 1);
    c
}

fn full<R: fulgurite::Retention>(host: &Host<Counter, R>, canvas: &mut Canvas) {
    canvas.clear(BG);
    host.render(canvas);
}

/// The frames a driven session produces, both ways, compared step by
/// step. Returns how many steps actually had partial damage, so a test
/// that silently degraded to `Damage::All` everywhere cannot pass by
/// being trivially correct.
fn drive(steps: &[i64]) -> (usize, usize) {
    drive_with::<fulgurite::Incremental>(steps)
}

/// The oracle comparison, over any [`Retention`](fulgurite::Retention).
///
/// Parameterised as of M13/T13.8, which added `Streaming<N>` — the
/// allocator-free retention the embedded profile uses. An
/// implementation nothing renders through is an implementation nobody
/// has checked, and "same pixels as a full redraw" is the only property
/// that matters about any of them.
fn drive_with<R: fulgurite::Retention>(steps: &[i64]) -> (usize, usize) {
    let mut host: Host<Counter, R> = Host::new(app(), W, H);
    host.set_stylesheet(&sheet());
    host.pump();

    let mut oracle = Canvas::new(W, H);
    let mut incremental = Canvas::new(W, H);
    full(&host, &mut oracle);
    full(&host, &mut incremental);

    let (mut partial_steps, mut checked) = (0, 0);
    for &count in steps {
        host.app.count = count;
        host.pump();

        full(&host, &mut oracle);
        match host.take_damage_for_age(1) {
            Damage::None => {}
            Damage::All => {
                incremental.clear(BG);
                host.render(&mut incremental);
            }
            // **Every region, not the bounding box** (M18). Rendering
            // only `clip_to`'s box would still be correct here and would
            // hide the whole point of the change: the oracle must see
            // the set the renderer will actually consume.
            d @ Damage::Regions(_) => {
                partial_steps += 1;
                for r in d.regions([0.0, 0.0, W as f32, H as f32]) {
                    incremental.clear_within(r, BG);
                    incremental.render_within(&host.list, r);
                }
            }
        }
        checked += 1;
        assert_eq!(
            oracle.pixels, incremental.pixels,
            "count {count}: partial redraw differs from a full one"
        );
    }
    (checked, partial_steps)
}

#[test]
fn every_count_from_minus_twelve_to_twelve_renders_identically_both_ways() {
    let steps: Vec<i64> = (-12..=12).collect();
    let (checked, partial) = drive(&steps);
    assert_eq!(checked, 25);
    assert!(partial >= 20, "only {partial} of {checked} steps had a partial rect; the test would pass trivially");
}

#[test]
fn a_frame_that_changes_nothing_reports_no_damage() {
    let mut host: Host<Counter> = Host::new(app(), W, H);
    host.set_stylesheet(&sheet());
    host.pump();
    host.pump();
    assert_eq!(host.damage(), Damage::None, "an idle frame damages nothing");

    host.app.count = 5;
    host.pump();
    assert!(matches!(host.damage(), Damage::Regions(_)), "a changed count damages a region");
    host.pump();
    assert_eq!(host.damage(), Damage::None, "and settles again");
}

/// **Covers**, asserted (M91/T91.2, R-tests-vacuous-2): every pixel of the
/// value label's box lies in some region of `damage().regions()` -- the
/// set a renderer replays, not `clip_to`'s bounding box, which would cover
/// the label whenever any region on either side of it did. The first
/// version discarded its probe (`let _ = v`) and asserted only that the
/// box was inside the frame.
#[test]
fn the_damage_rect_is_smaller_than_the_frame_but_covers_what_moved() {
    let mut host: Host<Counter> = Host::new(app(), W, H);
    host.set_stylesheet(&sheet());
    host.pump();
    host.app.count = 7;
    host.pump();

    let vp = [0.0, 0.0, W as f32, H as f32];
    let regions: Vec<_> = host.damage().regions(vp).collect();
    let table = <<Counter as fulgurite::event::App>::Tree as fulgurite::Widget>::SUB_TABLE;
    let s = host.states[fulgurite::style::index_of_wid(table, "value").expect("no `#value` node")];
    let label = [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h];
    assert!(s.size.w >= 1.0 && s.size.h >= 1.0, "setup: the value label has no box: {label:?}");
    let (mut pixels, mut uncovered) = (0usize, Vec::new());
    for y in label[1] as i32..label[3].ceil() as i32 {
        for x in label[0] as i32..label[2].ceil() as i32 {
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            pixels += 1;
            if !regions.iter().any(|r| r[0] <= cx && cx <= r[2] && r[1] <= cy && cy <= r[3]) {
                uncovered.push((x, y));
            }
        }
    }
    println!(
        "value label {label:?}: {pixels} px, {} not in any of {} region(s) {regions:?} (bound 0)",
        uncovered.len(),
        regions.len()
    );
    assert!(
        uncovered.is_empty(),
        "the value label changed and {} of its {pixels} px are in no damage region, first {:?}",
        uncovered.len(),
        uncovered.first()
    );

    let r = host
        .damage()
        .clip_to(vp)
        .unwrap_or_else(|| panic!("expected a region, got {:?}", host.damage()));
    let area = (r[2] - r[0]) * (r[3] - r[1]);
    assert!(area < (W * H) as f32 * 0.5, "damage {r:?} is most of the frame; nothing was saved");
    assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[2] <= W as f32 && r[3] <= H as f32, "within the frame");
}

/// The same gate, on the retention an embedded host uses. `Streaming`
/// is the fixed-array form: no heap, and a frame longer than `N` falls
/// back to `Damage::All` rather than comparing against a slot that is
/// not its own.
#[test]
fn streaming_retention_renders_identically_to_a_full_redraw() {
    let steps: Vec<i64> = (-12..=12).collect();
    let (checked, partial) = drive_with::<fulgurite::Streaming<256>>(&steps);
    assert_eq!(checked, 25);
    assert!(partial >= 20, "only {partial} of {checked} steps had a partial rect");
}

/// A frame with more commands than the array holds must report
/// everything, not a rect computed from mismatched slots. `Streaming<2>`
/// cannot hold this tree, so every frame is `All` — and the pixels must
/// still agree, which is what proves the fallback is safe rather than
/// merely present.
#[test]
fn streaming_that_overflows_its_capacity_falls_back_to_all() {
    let steps: Vec<i64> = (0..6).collect();
    let (checked, partial) = drive_with::<fulgurite::Streaming<2>>(&steps);
    assert_eq!(checked, 6);
    assert_eq!(partial, 0, "an overflowing capacity must never claim a partial rect");
}

#[test]
fn rebuild_retention_always_reports_everything() {
    // The oracle's own behaviour, asserted so a refactor cannot quietly
    // make `Rebuild` incremental and hollow out every gate above.
    let mut host: Host<Counter, fulgurite::Rebuild> = Host::new(app(), W, H);
    host.set_stylesheet(&sheet());
    host.pump();
    host.pump();
    assert_eq!(host.damage(), Damage::All, "an idle frame still redraws everything");
    assert_eq!(host.take_damage_for_age(1), Damage::All);
    assert_eq!(core::mem::size_of::<fulgurite::Rebuild>(), 0, "and costs no memory");
}

#[test]
fn a_resize_forces_a_full_redraw() {
    let mut host: Host<Counter> = Host::new(app(), W, H);
    host.set_stylesheet(&sheet());
    host.pump();
    host.app.count = 3;
    host.pump();
    host.resize(W + 40, H);
    host.pump();
    assert_eq!(host.damage(), Damage::All, "nothing retained describes the new viewport");
}

#[test]
fn damage_accumulates_across_the_pumps_of_one_presented_frame() {
    // `age` counts presents; a shell may pump more than once for one
    // frame (the tally re-cascades when the sign flips). Every pump's
    // damage belongs to the one frame that reaches the screen, so
    // banking must happen at present time, not at pump time.
    let mut host: Host<Counter> = Host::new(app(), W, H);
    host.set_stylesheet(&sheet());
    host.pump();
    host.take_damage_for_age(1); // the first frame, presented

    host.app.count = 4;
    host.pump();
    let first = host.damage();
    host.app.count = 400;
    host.pump();
    let second = host.damage();

    let banked = host.take_damage_for_age(1);
    assert_eq!(banked, first.union(second), "both pumps land on one present");
    assert_eq!(host.take_damage_for_age(1), Damage::None, "and are not banked twice");
}

#[test]
fn buffer_age_unions_the_frames_a_stale_buffer_missed() {
    let mut host: Host<Counter> = Host::new(app(), W, H);
    host.set_stylesheet(&sheet());
    host.pump();
    host.take_damage_for_age(1);

    // Three presented frames, each damaging a region.
    let mut each = Vec::new();
    for c in [1i64, 20, 300] {
        host.app.count = c;
        host.pump();
        each.push(host.take_damage_for_age(1));
    }
    // Nothing has changed since the last present, so a buffer one
    // present old needs nothing; one three presents old needs the two
    // frames it missed.
    assert_eq!(host.take_damage_for_age(1), Damage::None);
    host.app.count = 9;
    host.pump();
    let three = host.take_damage_for_age(3);
    assert_eq!(three, three.union(each[2]), "age 3 covers the frames it missed");
    assert_eq!(host.take_damage_for_age(0), Damage::All, "unspecified contents");
    assert_eq!(host.take_damage_for_age(9), Damage::All, "older than we retain");
}

#[test]
fn an_aged_buffer_redrawn_from_its_union_matches_a_full_render() {
    // The property the age argument exists for: a double-buffered
    // surface hands back the frame from *two* presents ago, and
    // redrawing only the last frame's damage into it leaves the frame
    // before that showing through.
    let mut host: Host<Counter> = Host::new(app(), W, H);
    host.set_stylesheet(&sheet());
    host.pump();

    let mut oracle = Canvas::new(W, H);
    let mut back = Canvas::new(W, H);
    full(&host, &mut oracle);
    full(&host, &mut back); // the "old" buffer, two presents behind
    host.take_damage_for_age(1);

    host.app.count = 44;
    host.pump();
    full(&host, &mut oracle); // frame 1, presented, but not into `back`
    host.take_damage_for_age(1);
    host.app.count = -7;
    host.pump();
    full(&host, &mut oracle); // frame 2

    let d =
        host.take_damage_for_age(2).clip_to([0.0, 0.0, W as f32, H as f32]).expect("some damage");
    back.clear_within(d, BG);
    back.render_within(&host.list, d);
    assert_eq!(oracle.pixels, back.pixels, "a 2-frame-old buffer needs 2 frames of damage");
}

// ---------------------------------------------------------------------
// Buffer age > 1, where it can fail (M91/T91.2, R-tests-vacuous-1).
//
// `take_damage_for_age(n > 1)` is what the default software window asks
// for. Both tests above changed the same label every frame, so the newest
// frame's damage covered every older frame's, and deleting the ring union
// -- or the dilation after it -- left them green. The arms below drive a
// retention directly with display lists whose changes are placed so that
// each mechanism is the only thing standing between an aged buffer and a
// stale pixel, and they assert that placement before they compare.
// ---------------------------------------------------------------------

use fulgurite::display::{DisplayList, Material, Painter, Rect, Renderer, Scene};
use fulgurite::retain::{Incremental, Recording, Retention};

const AW: u32 = 320;
const PANEL: Material = Material { blur: 6.0, tint: Color(255, 255, 255, 40), ..Material::FROSTED };
const AH: u32 = 160;

/// Static stripes, then `bars` (rect, colour) on top, then an optional
/// frosted panel over the stripes.
fn scene(ret: &mut Incremental, bars: &[(Rect, Color)], glass: Option<Rect>) -> DisplayList {
    let mut l = DisplayList::new();
    {
        let mut p = Recording::new(&mut l, ret);
        let p: &mut dyn Painter = &mut p;
        for k in 0..16 {
            let x = k as f32 * 20.0;
            p.rect([x, 0.0, x + 10.0, AH as f32], Color(40 + 12 * k as u8, 60, 120, 255));
        }
        for &(r, c) in bars {
            p.rect(r, c);
        }
        if let Some(g) = glass {
            p.glass(g, 8.0, PANEL);
        }
    }
    l
}

fn differing(a: &Canvas, b: &Canvas) -> usize {
    a.pixels.chunks_exact(4).zip(b.pixels.chunks_exact(4)).filter(|(x, y)| x != y).count()
}

fn regions_of(d: Damage) -> Vec<Rect> {
    d.regions([0.0, 0.0, AW as f32, AH as f32]).collect()
}

/// Runs frames 0..=n of `frames(k)`, presenting each, with `back` drawn
/// at frame 0 only; at the last present asks for `age = n`, redraws
/// `back` over those regions and returns (each frame's age-1 damage, the
/// aged damage, px differing from a full render of the last frame).
fn aged(frames: &dyn Fn(usize) -> (Vec<(Rect, Color)>, Option<Rect>), n: usize) -> (Vec<Damage>, Damage, usize) {
    let mut ret = Incremental::default();
    let (bars, g) = frames(0);
    let l = scene(&mut ret, &bars, g);
    let _ = ret.finish();
    let _ = ret.take_damage_for_age(1);
    let mut back = Canvas::new(AW, AH);
    back.clear(BG);
    back.render_scene(Scene::whole(&l, AW, AH));
    let (mut each, mut aged) = (Vec::new(), Damage::None);
    let mut last = l;
    for k in 1..=n {
        let (bars, g) = frames(k);
        last = scene(&mut ret, &bars, g);
        each.push(ret.finish());
        if k < n {
            let _ = ret.take_damage_for_age(1);
        } else {
            aged = ret.take_damage_for_age(n as u8);
        }
    }
    let mut full = Canvas::new(AW, AH);
    full.clear(BG);
    full.render_scene(Scene::whole(&last, AW, AH));
    for r in regions_of(aged) {
        back.clear_within(r, BG);
        back.render_within(&last, r);
    }
    (each, aged, differing(&full, &back))
}

/// Three frames, three disjoint changes: the newest frame's damage holds
/// none of the older two, so an age-3 buffer is right only if the ring's
/// entries are unioned in. With the union loop deleted, the two older bars
/// stay at frame 0's colour.
#[test]
fn an_age_3_buffer_needs_the_older_frames_disjoint_damage() {
    let bars = [[10.0, 10.0, 50.0, 30.0], [140.0, 70.0, 180.0, 90.0], [270.0, 120.0, 310.0, 140.0]];
    let frames = |k: usize| {
        let v = bars
            .iter()
            .enumerate()
            .map(|(i, &r)| (r, if k > i { Color(230, 200, 40, 255) } else { Color(200, 40, 40, 255) }))
            .collect();
        (v, None)
    };
    let (each, aged, diff) = aged(&frames, 3);
    for (k, d) in each.iter().enumerate() {
        println!("frame {}: {:?}", k + 1, regions_of(*d));
    }
    println!("age 3: {:?}; {diff} px differ from a full render (bound 0)", regions_of(aged));
    // Setup: each frame changed one bar, and no frame's damage touches another's.
    for (k, d) in each.iter().enumerate() {
        assert!(matches!(d, Damage::Regions(_)), "setup: frame {} reported {d:?}", k + 1);
        for (j, e) in each.iter().enumerate() {
            if j != k {
                for r in regions_of(*e) {
                    assert!(!d.intersects(r), "setup: frames {} and {} overlap, so the newest covers the older", k + 1, j + 1);
                }
            }
        }
    }
    assert_ne!(aged, each[2], "age 3 is the newest frame's damage alone: the ring was not unioned");
    assert_eq!(diff, 0, "an age-3 buffer redrawn over its damage differs from a full render by {diff} px");
}

/// The dilation after the union (`take_damage_for_age`'s trailing
/// `dilate`). It matters only when merging two banked regions makes a box
/// that newly crosses a backdrop-reading panel's source: each frame alone
/// missed the panel, so each was closed without it, but their merged box
/// cuts through it, and a partial redraw of that box re-blurs the panel
/// from pixels outside the box that already hold its previous output.
/// Frame 1 changes a bar left of the panel's source; frame 2 one
/// overlapping that bar and running above the source. Neither touches the
/// source; their merged box cuts through the panel itself.
#[test]
fn an_aged_union_that_newly_crosses_a_glass_source_is_dilated() {
    let glass = [170.0, 70.0, 230.0, 158.0];
    let src = fulgurite::display::glass_source(glass, &PANEL);
    let left = [10.0, 20.0, src[0] - 5.0, 150.0];
    let above = [left[2] - 20.0, 5.0, 315.0, src[1] - 3.0];
    println!("panel {glass:?}, its source {src:?}; left bar {left:?}, top bar {above:?}");
    let frames = |k: usize| {
        let c = |on: bool| if on { Color(230, 200, 40, 255) } else { Color(200, 40, 40, 255) };
        (vec![(left, c(k >= 1)), (above, c(k >= 2))], Some(glass))
    };
    let (each, aged, diff) = aged(&frames, 3);
    for (k, d) in each.iter().enumerate() {
        println!("frame {}: {:?}", k + 1, regions_of(*d));
    }
    println!("age 3: {:?}; {diff} px differ from a full render (bound 0)", regions_of(aged));
    // Setup: frames 1 and 2 each changed, frame 3 nothing; neither change
    // reached the panel's source (`dilate` would have grown it to hold
    // the panel), and their merged box crosses the panel without holding it.
    assert!(matches!(each[0], Damage::Regions(_)) && matches!(each[1], Damage::Regions(_)), "setup: {each:?}");
    assert_eq!(each[2], Damage::None, "setup: frame 3 changes nothing");
    for d in &each[..2] {
        assert!(!d.intersects(src), "setup: a single frame's damage {:?} touches the source", regions_of(*d));
    }
    let merged = Damage::rect(left).union(Damage::rect(above));
    let b = merged.clip_to([0.0, 0.0, AW as f32, AH as f32]).unwrap();
    println!("merged box {b:?}");
    assert!(
        merged.intersects(glass) && b[3] < glass[3],
        "setup: the merged box {b:?} must cut through the panel {glass:?}, not contain it"
    );
    let a = aged
        .clip_to([0.0, 0.0, AW as f32, AH as f32])
        .unwrap_or_else(|| panic!("the age-3 damage is {aged:?}: the older frames were not unioned in"));
    assert!(a[3] >= glass[3].min(AH as f32), "the age-3 damage {a:?} cuts through the panel {glass:?}: the union was not dilated");
    assert_eq!(diff, 0, "an age-3 buffer over a glass panel differs from a full render by {diff} px");
}

/// R-wgpu-3's damage and panel, shared with `fulgurite-wgpu`'s
/// `parity.rs`: a 200 × 400 viewport, vertical stripes, and a
/// `FROSTED` panel the stripes are blurred under.
const OVER_W: u32 = 200;
const OVER_H: u32 = 400;
const OVER_PANEL: Rect = [60.0, 40.0, 140.0, 120.0];

fn over_scene() -> DisplayList {
    let mut l = DisplayList::new();
    {
        let p: &mut dyn Painter = &mut l;
        for k in 0..10 {
            let x = k as f32 * 20.0;
            p.rect([x, 0.0, x + 10.0, OVER_H as f32], Color(40 + 20 * k as u8, 60, 120, 255));
        }
        p.glass(OVER_PANEL, 12.0, Material::FROSTED);
    }
    l
}

/// **Overlapping damage regions over a glass panel** (M91/T91.62,
/// R-wgpu-3). `Damage::union` of `[20,0,180,160]`, `[0,100,15,320]` and
/// `[10,170,200,200]`: the third push grew the second region until it
/// overlapped the first, which the push had already passed, so the set
/// read `[[20,0,180,160], [0,100,200,320]]`. The first holds the panel's
/// source; the second, drawn after it, cuts through the panel and
/// re-blurs it from pixels outside itself that already hold the first
/// region's finished panel. Nothing had drawn a partial frame over
/// overlapping regions and a backdrop reader: the oracle's own regions
/// come from retention, which had never produced an overlapping pair
/// over a panel.
#[test]
fn overlapping_damage_over_a_glass_panel_redraws_like_a_full_frame() {
    let view = [0.0, 0.0, OVER_W as f32, OVER_H as f32];
    let d = Damage::rect([20.0, 0.0, 180.0, 160.0])
        .union(Damage::rect([0.0, 100.0, 15.0, 320.0]))
        .union(Damage::rect([10.0, 170.0, 200.0, 200.0]));
    let regions: Vec<Rect> = d.regions(view).collect();
    let src = fulgurite::display::glass_source(OVER_PANEL, &Material::FROSTED);
    println!("regions {regions:?}; the panel {OVER_PANEL:?} reads {src:?}");
    // Setup: the damage holds the panel's whole source, so a partial
    // redraw over it owes a full one exactly.
    let inside = |x: f32, y: f32| regions.iter().any(|r| x >= r[0] && x < r[2] && y >= r[1] && y < r[3]);
    let held = (src[1].max(0.0) as u32..src[3].min(OVER_H as f32) as u32)
        .all(|y| (src[0].max(0.0) as u32..src[2].min(OVER_W as f32) as u32).all(|x| inside(x as f32 + 0.5, y as f32 + 0.5)));
    assert!(held, "setup: the damage {regions:?} does not hold the panel's source {src:?}");
    let l = over_scene();
    let mut full = Canvas::new(OVER_W, OVER_H);
    full.clear(BG);
    full.render_scene(Scene::whole(&l, OVER_W, OVER_H));
    // The buffer holds the same frame already; redrawing its damage must
    // change nothing.
    let mut back = Canvas::new(OVER_W, OVER_H);
    back.clear(BG);
    back.render_scene(Scene::whole(&l, OVER_W, OVER_H));
    for r in &regions {
        back.clear_within(*r, BG);
        back.render_within(&l, *r);
    }
    let diff = differing(&full, &back);
    println!("software partial vs full over {} region(s): {diff} px differ (bound 0)", regions.len());
    assert_eq!(diff, 0, "a partial redraw over these regions differs from a full render by {diff} px");
}
