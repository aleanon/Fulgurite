//! **A closed deep clip scope restores its parent's clip** — M100/T100.10
//! (`docs/plan-review-fixes-fc924cb5.md`, R-o-critic-1, Q1 (a)).
//!
//! R9's nest (`r9-critic/deepclip`): `outer` full-window clips, scope A
//! (the window), scope B (`[0,0,8,8]`) holding an 8x8 rect, B closed, then
//! a sibling inside A. Past `MAX_CLIPS` the canvas folded every deeper
//! scope into one rect and closing one did not undo it, so the sibling was
//! clipped to B: 1,088 px inked at `outer` 0 to 7 and 64 from 8 up.
//!
//! Two legs, each of which must ink at every `outer` from 0 to 16 what it
//! inks at 0: the canvas's **raster** (a 32x32 rect), and its **text
//! pass** (`prepare`, its own clip stack, which culls a run before the
//! raster sees it), a run drawn with the pinned face, since the block
//! stand-in is not shaped through `prepare`. Here and not in
//! `clip_test.rs` because the face needs `fonts`. The `Band`'s two paths
//! are `fulgurite-device`'s `tests/deep_clip.rs`.

use fulgurite::{Cmd, Color, DisplayList};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::FontStack;
use fulgurite_shell::CLEAR;

#[path = "fonts/pinned.rs"]
mod pinned;

fn deep_nest(outer: usize, sibling: Cmd) -> DisplayList {
    let mut l = DisplayList::new();
    l.text.push_str("Hxxx");
    let whole = Cmd::PushClip { rect: [0.0, 0.0, 64.0, 64.0] };
    l.cmds.extend(std::iter::repeat_n(whole, outer + 1));
    l.cmds.push(Cmd::PushClip { rect: [0.0, 0.0, 8.0, 8.0] });
    l.cmds.push(Cmd::Rect { rect: [0.0, 0.0, 8.0, 8.0], color: Color(255, 0, 0, 255) });
    l.cmds.push(Cmd::PopClip);
    l.cmds.push(sibling);
    l.cmds.extend(std::iter::repeat_n(Cmd::PopClip, outer + 1));
    l
}

fn inked(stack: &FontStack, list: &DisplayList) -> usize {
    let mut c = Canvas::with_font(64, 64, stack);
    c.clear(CLEAR);
    <Canvas as fulgurite::Renderer>::render_scene(&mut c, fulgurite::Scene::whole(list, 64, 64));
    (c.ink_fraction(CLEAR) * 4096.0).round() as usize
}

#[test]
fn a_closed_deep_clip_scope_restores_its_parents_clip() {
    let stack = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let rect = Cmd::Rect { rect: [16.0, 16.0, 48.0, 48.0], color: Color(0, 0, 255, 255) };
    let text = Cmd::Text {
        rect: [16.0, 16.0, 48.0, 32.0],
        text: (0, 4),
        size: 12.0,
        weight: 400.0,
        line_height: 0,
        look: fulgurite::style::TextLook::START,
        color: Color(10, 10, 10, 255),
    };
    let mut bad = Vec::new();
    for (leg, sibling) in [("raster", rect), ("text", text)] {
        let at0 = inked(&stack, &deep_nest(0, sibling));
        assert!(at0 > 64, "setup: the {leg} leg's sibling drew nothing at depth 0 ({at0} px)");
        let mut row = Vec::new();
        for outer in 0..=16 {
            let px = inked(&stack, &deep_nest(outer, sibling));
            row.push(format!("{outer}:{px}"));
            if px != at0 {
                bad.push(format!("{leg} leg at outer {outer}: {px} px inked, {at0} at depth 0"));
            }
        }
        println!("deep clip, {leg} leg (want {at0} at every outer): {}", row.join(" "));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The contrast walk keeps an exact stack (a `Vec`), so it judged the
/// sibling run that the canvas, past the fold, never drew (R9 §5). Now
/// both agree: at every `outer` the run is measured and not `clipped`,
/// and the canvas inks it.
#[test]
fn the_contrast_walk_judges_the_run_the_canvas_draws() {
    let stack = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let text = Cmd::Text {
        rect: [16.0, 16.0, 48.0, 32.0],
        text: (0, 4),
        size: 12.0,
        weight: 400.0,
        line_height: 0,
        look: fulgurite::style::TextLook::START,
        color: Color(10, 10, 10, 255),
    };
    let at0 = inked(&stack, &deep_nest(0, text));
    let mut bad = Vec::new();
    let mut row = Vec::new();
    for outer in 0..=16 {
        let list = deep_nest(outer, text);
        let r = fulgurite_shell::contrast::text_contrast(&list, CLEAR);
        let px = inked(&stack, &list);
        row.push(format!("{outer}:{}m/{}c/{px}px", r.measured.len(), r.clipped));
        if r.measured.len() != 1 || r.clipped != 0 || px != at0 {
            bad.push(format!("outer {outer}: contrast measured {} clipped {}, canvas {px} px (want 1, 0, {at0})", r.measured.len(), r.clipped));
        }
    }
    println!("deep clip, contrast against canvas (measured/clipped/inked): {}", row.join(" "));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Not with this crate's `shader`: the catalogue's `ShaderView` is behind
/// `cfg(feature = "shader")`, which here would name the shell's feature
/// (as in `disabled.rs`). The default `fonts` run builds it.
#[cfg(not(feature = "shader"))]
#[path = "../../fulgurite-widgets/tests/catalogue/mod.rs"]
mod catalogue;

#[cfg(not(feature = "shader"))]
#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Page {
    cat: catalogue::Ui,
}

#[cfg(not(feature = "shader"))]
#[derive(fulgurite::App, Default)]
struct PageApp {
    #[tree]
    ui: Page,
    #[state]
    st: catalogue::CatApp,
}

/// **The catalogue's deepest clip nesting**, which decides R9's severity
/// (plan T100.10: S2 if a shipped tree reaches ten scopes, the depth at
/// which a fold first goes stale). Every widget, painted whole into one
/// list; printed beside the streaming limit.
#[cfg(not(feature = "shader"))]
#[test]
fn the_catalogues_clip_nesting_is_counted() {
    let app = PageApp { ui: Page { cat: catalogue::build() }, ..PageApp::default() };
    let mut h: fulgurite_shell::Host<PageApp> = fulgurite_shell::Host::new(app, 800, 20_000);
    let mut m = fulgurite_shell::text::FontMetrics::new(FontStack::from_bytes(pinned::bytes(), None).expect("face"));
    h.pump_with(&mut m);
    let mut dl = DisplayList::new();
    fulgurite::pass::paint(&h.app.ui, &h.states, &mut dl);
    let (mut now, mut deepest, mut clips) = (0usize, 0usize, 0usize);
    for c in &dl.cmds {
        match c {
            Cmd::PushClip { .. } => {
                now += 1;
                clips += 1;
                deepest = deepest.max(now);
            }
            Cmd::PopClip => now = now.saturating_sub(1),
            _ => {}
        }
    }
    println!(
        "catalogue: {} commands, {clips} clip scopes, deepest nesting {deepest} (a fold goes stale past {}; streaming limit {})",
        dl.cmds.len(),
        fulgurite::raster::MAX_CLIPS,
        fulgurite::raster::MAX_CLIPS
    );
    assert!(clips > 0, "setup: the catalogue painted no clip scope, so its nesting reads nothing");
}
