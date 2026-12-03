//! **Tab reveals what it focuses, and the ring stays inside its
//! scroller** — M95/T95.9 (R-i-frame-2), on T95.8's request
//! (`docs/reveal-decision.md`).
//!
//! A 100 px `ScrollView` holds four 60 px buttons. Tab three times
//! reaches `b2`, which sits at 120..180, below the fold. Until T95.9
//! nothing scrolled it into view (the offset stayed 0), and the focus
//! ring was drawn after the tree at clip depth 0, so it was painted
//! 16 px below the scroller over whatever lay there, round a control
//! nobody could see.
//!
//! The other directions, in the same file: a key the focused control
//! declined and the scroller took (PageUp from a button) is not undone
//! by a reveal; a press that focuses reveals nothing; and a ring whose
//! control is scrolled out by the page is clipped to the page.

use fulgurite::display::{Cmd, Rect};
use fulgurite::event::{EventCtx, Key};
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::scroll::ScrollView;
use fulgurite_widgets::Button;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Rows {
    #[widget_id("b0")]
    b0: Button<W>,
    #[widget_id("b1")]
    b1: Button<W>,
    #[widget_id("b2")]
    b2: Button<W>,
    #[widget_id("b3")]
    b3: Button<W>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("scroll")]
    scroll: ScrollView<Rows>,
}

#[derive(DeriveApp, Default)]
struct W {
    #[tree]
    ui: Ui,
    clicks: u32,
}

fn idx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap()
}

fn host<I: Invalidation>() -> Host<W, Incremental, I> {
    let mut w = W::default();
    let r = &mut w.ui.scroll.content;
    for (b, l) in [(&mut r.b0, "zero"), (&mut r.b1, "one"), (&mut r.b2, "two"), (&mut r.b3, "three")] {
        b.label = l;
        b.on_click = Some(|a: &mut W, _: &EventCtx| a.clicks += 1);
    }
    let mut h: Host<W, Incremental, I> = Host::new(w, 200, 300);
    let mut rules = vec![Rule::new(Selector::Id("scroll"), Patch::new().height(Length::Fixed(100.0)))];
    for id in ["b0", "b1", "b2", "b3"] {
        rules.push(Rule::new(Selector::Id(id), Patch::new().height(Length::Fixed(60.0)).width(Length::Fixed(150.0))));
    }
    h.set_stylesheet(Box::leak(rules.into_boxed_slice()));
    h.pump();
    h.pump();
    h
}

fn key<I: Invalidation>(h: &mut Host<W, Incremental, I>, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.post(Event::Key { key: k, down: false });
    h.pump();
}

/// The scroller's box, `[x0, y0, x1, y1]`.
fn view<I: Invalidation>(h: &Host<W, Incremental, I>) -> Rect {
    let v = h.states[idx("scroll")];
    [v.pos.x, v.pos.y, v.pos.x + v.size.w, v.pos.y + v.size.h]
}

/// What of every stroked rect is left after the clips it was drawn
/// under: the part a renderer inks.
fn inked_strokes<I: Invalidation>(h: &Host<W, Incremental, I>) -> Vec<Rect> {
    let mut clips: Vec<Rect> = Vec::new();
    let mut out = Vec::new();
    for c in &h.list.cmds {
        match c {
            Cmd::PushClip { rect } => {
                let top = clips.last().copied().unwrap_or([f32::MIN, f32::MIN, f32::MAX, f32::MAX]);
                clips.push([rect[0].max(top[0]), rect[1].max(top[1]), rect[2].min(top[2]), rect[3].min(top[3])]);
            }
            Cmd::PopClip => {
                clips.pop();
            }
            Cmd::StrokedRect { rect, .. } => {
                let c = clips.last().copied().unwrap_or([f32::MIN, f32::MIN, f32::MAX, f32::MAX]);
                let r = [rect[0].max(c[0]), rect[1].max(c[1]), rect[2].min(c[2]), rect[3].min(c[3])];
                if r[2] > r[0] && r[3] > r[1] {
                    out.push(r);
                }
            }
            _ => {}
        }
    }
    out
}

fn tab_reveals<I: Invalidation>(name: &str) {
    let mut h = host::<I>();
    let b2 = idx("b2");
    for _ in 0..3 {
        key(&mut h, Key::Tab);
    }
    h.pump();
    let v = view(&h);
    let s = h.states[b2];
    let scroll = h.app.ui.scroll.scroll;
    println!(
        "{name}: focus {:?} (b2 {b2}); scroller y {}..{}; b2 y {}..{}; scroll {scroll}",
        h.input.focus,
        v[1],
        v[3],
        s.pos.y,
        s.pos.y + s.size.h
    );
    assert_eq!(h.input.focus, Some(b2 as u32), "{name}: setup: three Tabs reach b2");
    assert!(
        s.pos.y >= v[1] && s.pos.y + s.size.h <= v[3],
        "{name}: Tab focused b2 below the fold and did not scroll it into view: b2 y {}..{} against the scroller's {}..{} (scroll {scroll})",
        s.pos.y,
        s.pos.y + s.size.h,
        v[1],
        v[3]
    );
    for r in inked_strokes(&h) {
        assert!(
            r[1] >= v[1] && r[3] <= v[3],
            "{name}: a stroke inks {r:?} outside the scroller's {v:?}"
        );
    }
}

#[test]
fn tab_reveals_a_control_below_the_fold_boundaries() {
    tab_reveals::<Boundaries<256>>("boundaries");
}

#[test]
fn tab_reveals_a_control_below_the_fold_everything() {
    tab_reveals::<Everything>("everything");
}

/// The ring of a focused control the page scrolled away is clipped to
/// the page: PageUp from `b2` scrolls the page back to the top (the
/// button declines the key, the scroller takes it), and that must stand
/// — a reveal after it would undo the page the user just turned.
fn ring_clipped<I: Invalidation>(name: &str) {
    let mut h = host::<I>();
    let b2 = idx("b2");
    for _ in 0..3 {
        key(&mut h, Key::Tab);
    }
    let revealed = h.app.ui.scroll.scroll;
    key(&mut h, Key::PageUp);
    h.pump();
    let v = view(&h);
    let s = h.states[b2];
    let scroll = h.app.ui.scroll.scroll;
    let strokes = inked_strokes(&h);
    println!(
        "{name}: scroll {revealed} -> {scroll} after PageUp; b2 y {}..{}; inked strokes {strokes:?}",
        s.pos.y,
        s.pos.y + s.size.h
    );
    assert_eq!(h.input.focus, Some(b2 as u32), "{name}: setup: b2 keeps focus");
    assert!(revealed > 0.0, "{name}: setup: the Tab revealed b2");
    assert_eq!(scroll, 0.0, "{name}: the page PageUp turned was scrolled back by a reveal");
    assert!(s.pos.y >= v[3], "{name}: setup: b2 is below the fold again");
    for r in strokes {
        assert!(
            r[1] >= v[1] && r[3] <= v[3],
            "{name}: the focus ring of a control scrolled out of its scroller inks {r:?} outside the scroller's {v:?}"
        );
    }
}

#[test]
fn a_ring_below_the_fold_is_clipped_boundaries() {
    ring_clipped::<Boundaries<256>>("boundaries");
}

#[test]
fn a_ring_below_the_fold_is_clipped_everything() {
    ring_clipped::<Everything>("everything");
}

/// A press that focuses reveals nothing: what was clicked is on screen.
/// `b1` (60..120) shows its top 40 px; clicking there focuses it with
/// the ring hidden, and the page does not move.
#[test]
fn a_press_that_focuses_does_not_scroll() {
    let mut h = host::<Boundaries<256>>();
    let b1 = idx("b1");
    let s = h.states[b1];
    let (x, y) = (s.pos.x + 20.0, s.pos.y + 20.0);
    h.post(Event::down(x, y));
    h.post(Event::up(x, y));
    h.pump();
    h.pump();
    println!("press: focus {:?}, scroll {}", h.input.focus, h.app.ui.scroll.scroll);
    assert_eq!(h.input.focus, Some(b1 as u32), "setup: the press focused b1");
    assert_eq!(h.app.ui.scroll.scroll, 0.0, "a press that focused a partly shown control scrolled the page");
}
