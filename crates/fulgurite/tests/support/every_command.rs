//! **A painter that wraps another must forward every `Painter` method,
//! provided ones included** — the check, shared by
//! `crates/fulgurite/tests/overlay.rs` (`Deferring`,
//! `deferring_forwards_every_command`) and `benches/tests/paint_sink.rs`
//! (the bench's forwarder, `benches::fwd::Fwd`, since M64/T64.0).
//!
//! A provided body acts on the *wrapper* instead of forwarding, so a
//! wrapper that inherits one silently rewrites the frame: `Deferring`
//! inherited four and dropped every `Line` and `Image` under an overlay
//! pass for a year (`AGENT.md`'s last paragraph). [`paint`] calls every
//! command-producing method with arguments a lossy forward would change;
//! [`assert_forwards`] compares the wrapped stream with the unwrapped one
//! and **names the kind** a wrapper dropped or rewrote. The queries a
//! command stream cannot show (`clip_bounds`, `defer`, `in_arena`) need a
//! leaf that answers them, which is [`Surfaced`].
//!
//! Not a test target: Cargo builds only `tests/*.rs` and `tests/*/main.rs`,
//! so a file in `tests/support/` is compiled only where a test includes it.
//! The shader bracket is not here: its methods exist behind a feature each
//! including crate spells differently (`shader` in the core,
//! `fulgurite_shader` outside it), so each checks it itself.

#![allow(dead_code)]

use fulgurite::display::{Color, DisplayList, GradShape, ImageId, Material, PathEl, PathPaint, Painter, Rect, Stops};
use fulgurite::Point;

/// How many commands [`paint`] puts in a `DisplayList`.
pub const COMMANDS: usize = 8;

/// One call of every command-producing method, each with an argument a
/// lossy forward would drop.
pub fn paint(p: &mut dyn Painter) {
    p.rect([0.0, 0.0, 10.0, 10.0], Color(1, 2, 3, 255));
    p.line(Point { x: 0.0, y: 0.0 }, Point { x: 9.0, y: 9.0 }, 1.0, Color(9, 9, 9, 255));
    // M82/T82.2: a radial, rounded gradient, so a forward that rebuilt the
    // shape (as `Linear`) or dropped the corner changes the stream.
    p.gradient(
        [0.0, 0.0, 10.0, 10.0],
        Stops::two(Color(10, 0, 0, 255), Color(0, 0, 10, 255)),
        GradShape::Radial { center: [0.25, 0.75], radius: 0.5 },
        3.0,
    );
    // M84/T84.2: a frame that is not 0, so a forward that dropped it
    // (`frame: 0`, a still) changes the stream.
    p.image([0.0, 0.0, 10.0, 10.0], ImageId(1), Color(255, 255, 255, 255), 3);
    p.glass([0.0, 0.0, 10.0, 10.0], 4.0, Material::FROSTED);
    // M80/T80.1: the required text body, with a line pitch a wrong forward
    // (through `inner.text_weighted`) would drop — and an alignment that is
    // not `Start` (M63/T63.3), which it would drop too, and a decoration
    // (M64/T64.12), which shares the alignment's byte.
    let look = fulgurite::style::TextLook::new(fulgurite::style::TextAlign::End, fulgurite::style::TextDecoration::Underline);
    p.text_run([0.0, 0.0, 40.0, 30.0], "two\nlines", 12.0, 400.0, 24, look, Color(4, 5, 6, 255));
    // M63/T63.6: a required method whose colour and offset are its own
    // parameters, so a forward that dropped either (the old hard-coded 30%
    // black, or the drop) changes the stream.
    p.shadow([2.0, 2.0, 30.0, 20.0], 4.0, 6.0, Some(Point { x: -3.0, y: 5.0 }), Color(200, 10, 10, 120));
    // M82/T82.5: a required method, with a transform that is not the
    // identity, so a forward that dropped the path or rebuilt `xf` changes
    // the stream.
    p.path(
        &[
            PathEl::Move(Point { x: 1.0, y: 1.0 }),
            PathEl::Quad(Point { x: 5.0, y: 0.0 }, Point { x: 9.0, y: 9.0 }),
            PathEl::Close,
        ],
        [0.5, 0.25, -0.25, 0.5, 3.0, 4.0],
        PathPaint { fill: Color(7, 7, 7, 255), stroke: Color(8, 8, 8, 255), width: 2.0 },
    );
}

/// A command's kind: its variant's name, `Line` for `Cmd::Line { .. }`.
pub fn kind(c: &fulgurite::Cmd) -> String {
    let d = format!("{c:?}");
    d.split(|ch: char| !ch.is_alphanumeric()).next().unwrap_or_default().to_string()
}

/// `wrapped` is `direct` painted through `what`: the same commands, in
/// order, and the same path elements. A dropped or rewritten command is
/// named by its kind before anything else is compared.
pub fn assert_forwards(what: &str, direct: &DisplayList, wrapped: &DisplayList) {
    let kinds = |l: &DisplayList| l.cmds.iter().map(kind).collect::<Vec<_>>();
    let (want, got) = (kinds(direct), kinds(wrapped));
    // Assert the setup happened before comparing: two empty lists are
    // equal, and that is the vacuous shape `AGENT.md` names.
    println!("{what}: {} commands in, {} out (want {COMMANDS}): {got:?}", want.len(), got.len());
    assert_eq!(want.len(), COMMANDS, "the unwrapped painter dropped something itself: {want:?}");
    let missing: Vec<&String> = want.iter().filter(|k| !got.contains(k)).collect();
    assert!(missing.is_empty(), "{what} dropped or rewrote every {missing:?} command: {want:?} became {got:?}");
    assert_eq!(want, got, "{what} changed which commands were painted");
    // The first command that differs, named, so a forward that keeps the
    // kind and drops a field (the line pitch through `text_weighted`) says
    // which command it changed.
    let first = direct.cmds.iter().zip(&wrapped.cmds).position(|(a, b)| a != b);
    assert!(
        first.is_none(),
        "{what} changed the command stream; first difference at {first:?}: {:?} became {:?}",
        first.map(|i| direct.cmds[i]),
        first.map(|i| wrapped.cmds[i]),
    );
    // The path's elements live beside the commands (M82/T82.5): equal
    // commands over different elements would be a different picture.
    assert_eq!(direct.paths, wrapped.paths, "{what} changed the path elements");
}

/// A leaf painter that **answers** the queries a `DisplayList` cannot:
/// `clip_bounds` with a surface (a list answers `None`, so wrapping one
/// could not show a wrapper that hid it), and `defer` and `in_arena` by
/// recording the call and taking the deferral.
pub struct Surfaced {
    pub bounds: Option<Rect>,
    pub deferred: Vec<(u32, u8)>,
    pub arenas: Vec<Option<(u32, u64)>>,
}

impl Surfaced {
    pub fn new(bounds: Option<Rect>) -> Surfaced {
        Surfaced { bounds, deferred: Vec::new(), arenas: Vec::new() }
    }
}

impl Painter for Surfaced {
    // M82/T82.3: a leaf with no fill table.
    fn fills(&self) -> &[fulgurite::style::Fill] {
        &[]
    }
    fn rect(&mut self, _: Rect, _: Color) {}
    fn text_run(&mut self, _: Rect, _: &str, _: f32, _: f32, _: u8, _: fulgurite::style::TextLook, _: Color) {}
    fn rounded_rect(&mut self, _: Rect, _: Color, _: f32) {}
    fn shadow(&mut self, _: Rect, _: f32, _: f32, _: Option<Point>, _: Color) {}
    fn stroked_rect(&mut self, _: Rect, _: Color, _: f32, _: f32) {}
    fn push_clip(&mut self, _: Rect) {}
    fn pop_clip(&mut self) {}
    fn path(&mut self, _: &[PathEl], _: fulgurite::display::Affine, _: PathPaint) {}
    fn clip_bounds(&self) -> Option<Rect> {
        self.bounds
    }
    fn defer(&mut self, i: u32, fade: u8) -> bool {
        self.deferred.push((i, fade));
        true
    }
    fn in_arena(&mut self, at: Option<(u32, u64)>) {
        self.arenas.push(at);
    }
}
