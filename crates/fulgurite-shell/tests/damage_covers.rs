//! **Every pixel the frames since a cursor changed is inside the damage the
//! agent reports since it** — M99/T99.0 (`docs/plan-review-fixes-a78486f0.md`,
//! R8 §3 A; the family gate for R-n-agent-1, -2 and -3, Q1).
//!
//! `ui.lastChange` and `ui.lastDamage` are computed from what the journal
//! signs (`crates/fulgurite-agent/src/journal.rs`). Every earlier test of
//! them asked whether the journal noticed what its author expected it to
//! notice: a container's seven fields, a leaf's own paint, its box. This
//! one asks the window (rule 14): for each step it notes the agent's frame,
//! applies the step, pumps to idle on the fake clock, takes the union of
//! `ui.lastDamage`'s regions since that frame, renders the frame before and
//! the last frame **in full** (not through damage), and asserts every
//! physical pixel that differs lies inside the union mapped to physical
//! pixels, one pixel of slack for the snap. The reporter's list is never the
//! domain; the frames are.
//!
//! **The domain is mechanical** (rules 1, 4, 16), over the shared catalogue
//! (`crates/fulgurite-widgets/tests/catalogue`), every kind its table holds
//! and every node of each (printed, "kinds N"), plus a small fixture of its
//! own for what the catalogue cannot exhibit ([`Extra`]: a column with room
//! on its main axis, a wrap of several lines, a row with room across it, a
//! scroller smaller than its content, and a repeater of derived rows with
//! room below the last, where a row's ink lands in no row's band).
//! The session shapes with the shell's pinned face and renders through it,
//! so a weight, a pitch or an alignment moves glyphs on every machine
//! alike:
//!
//! - **(a) properties.** Every row of the `.lss` property table
//!   (`fulgurite_lss::lower::PROPERTIES`, held to `Patch`'s setters by
//!   `tools/source-index/tests/lss_setters.rs`), `box-shadow` split into its
//!   three setters (spread, offset, colour) and every colour also given a
//!   palette role, so every setter is a step. Each is applied to **every
//!   node of one kind at a time** through a kind selector, over a base that
//!   makes it visible (a fill, a border, a shadow, a text colour), from one
//!   value to a second. Each property must change pixels on at least one
//!   kind (printed "steps N, steps that changed pixels M (bound >= 1)"), or
//!   name why it cannot here: `margin`, `opacity` and `align-self` are
//!   applied only under the core's opt-in `margin` and `opacity` features,
//!   and the pinned stack has one face, so a weight draws no new glyph.
//! - **(b) events.** Every [`EventKind`] decided by an exhaustive `match`
//!   ([`event_steps`]): pointer, wheel, keys and text sent to every node
//!   that has a box, a Tab through the focus chain with focus visible, and a
//!   control's overlay opened and closed while it holds focus. Every node
//!   starts from a fresh session; the tests are chunked by kind, so every
//!   node of one kind is judged in one test. **Each step must land**
//!   (M100/T100.17, R-o-gates-5): a step that never landed changes no
//!   pixel and misses none, so the verdict alone passed a no-op
//!   `Action::Focus` and a key family never sent. Per chunk it prints and
//!   bounds the nodes with a box (against the chunk's node count), the
//!   nodes `Action::Focus` focused (the key steps run first, on the fresh
//!   session, so nothing else can have focused it), and per [`EventKind`]
//!   decided into a group the steps that sent one and the steps that
//!   changed pixels: each at least 1, or the kind in [`NO_PIXELS`] with
//!   why (refused once it does change pixels). A step that sends two kinds
//!   (a Shift+Tab's `Modifiers`) credits both.
//! - **(c) palette.** The palette changed under a focused, visible ring.
//!
//! Families run at scale 1 and at scale 2 (R8's seam 4: the ring's outset
//! and the mapping's rounding). A step pumps until the session asks for no
//! further frame — not animating, no deadline within a second, and nothing
//! left for the next frame ([`Session::more_deferred`], as the window loop
//! asks) — handing each frame to the agent as the window does.
//!
//! **What it cannot see**: a change whose pixels are identical before and
//! after (that is no damage owed), and paint only the live window does over
//! a session (the panic screen, the reload bar), which their own live drives
//! check. It asserts nothing about over-reporting, which `just
//! widget-drive` bounds.
//!
//! [`KNOWN`] entries are keyed by (step, kind, scale), so one entry cannot
//! mask a second member of another kind, and a stale entry fails.

#[path = "../../fulgurite-widgets/tests/catalogue/mod.rs"]
mod catalogue;

use std::collections::{BTreeMap, BTreeSet};

use fulgurite::event::{ActionKind, EventKind, Key, KeyKind, Mods, Pan, PointerButton, TouchPhase};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Action, App, Color, Event};
use fulgurite_shell::session::{Crashing, FrameSource, Local, Screen, Session};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;
use serde_json::Value;

/// The page the session clears to.
const PAGE: Color = Color(255, 255, 255, 255);
/// Every fixture's logical width.
const WIDTH: f32 = 400.0;
/// The catalogue's logical height: every node of it laid out inside it
/// (asserted by [`Gate::new`]).
const HEIGHT: f32 = 2600.0;
/// Frames a step may present before it is called settled: a hang ceiling,
/// not a wait (the clock is the fake one `Session::frame` is handed).
const CEILING: usize = 90;

/// **The members found red when the gate was written**, each keyed by its
/// step and the kind it was applied to, the scales it misses at (a bit
/// each: 1 for scale 1, 2 for scale 2), and the finding whose fix closes
/// it. A step that misses pixels and is not here fails; an entry here whose
/// step ran and missed nothing fails too, so a fix removes its entries; and
/// [`known_entries_name_real_steps`] refuses one naming a step or a kind
/// the gate does not have.
const KNOWN: &[(&str, &str, u8, &str)] = &[];

/// Per (step, kind): pixels changed, pixels missed, and the physical box
/// of the missed ones.
type Misses = BTreeMap<(String, String), (usize, usize, Option<[u32; 4]>)>;

/// The smallest box holding both.
fn hull(a: Option<[u32; 4]>, b: Option<[u32; 4]>) -> Option<[u32; 4]> {
    match (a, b) {
        (Some(a), Some(b)) => Some([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]),
        (a, b) => a.or(b),
    }
}

/// Fold `from` into `into`, so two nodes of one kind add up rather than
/// the second replacing the first.
fn merge(into: &mut Misses, from: Misses) {
    for (k, (c, m, f)) in from {
        let e = into.entry(k).or_insert((0, 0, None));
        e.0 += c;
        e.1 += m;
        e.2 = hull(e.2, f);
    }
}

/// The failures over one test's steps at one scale: a miss no [`KNOWN`]
/// entry names, and a [`KNOWN`] entry for this scale whose step ran here
/// and missed nothing.
fn verdict(family: &str, scale: f32, misses: &Misses) -> Vec<String> {
    let bit = if scale == 1.0 { 1 } else { 2 };
    let mut bad = Vec::new();
    for ((key, kind), (changed, missed, first)) in misses {
        let known = KNOWN.iter().find(|(k, n, sc, _)| k == key && n == kind && sc & bit != 0);
        match (missed, known) {
            (0, Some((_, _, _, id))) => bad.push(format!("{family} at scale {scale}: KNOWN ({key}, {kind}) [{id}] no longer misses: remove it")),
            (0, None) | (_, Some(_)) => {}
            (m, None) => {
                bad.push(format!("{family} at scale {scale}: {key} on {kind}: {m} of {changed} changed pixels outside the damage, in the physical box {first:?}"))
            }
        }
    }
    bad
}

/// A screen that draws nothing: the gate renders the host's list itself.
struct Blind;

impl Screen for Blind {
    fn present(&mut self, _src: &mut dyn FrameSource, _page: Color) -> fulgurite_shell::session::FrameTimes {
        Default::default()
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        None
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
}


/// One step's verdict.
struct Judged {
    changed: usize,
    missed: usize,
    /// The physical box of the missed pixels.
    bbox: [u32; 4],
}

struct Gate<A: App + 'static> {
    s: Local<A, Crashing>,
    scale: f32,
    w: u32,
    h: u32,
    /// The last full render, in physical pixels: the "before" of the next
    /// step.
    last: Vec<u8>,
    /// Steps judged, per (step, kind).
    misses: Misses,
    steps: usize,
    canvas: Canvas,
    /// Rules every step's sheet starts with: the fixture's own layout,
    /// which a step's rule, coming after, overrides.
    prelude: &'static str,
    /// The kinds of the events [`Gate::post`] sent in the step under way.
    posted: BTreeSet<EventKind>,
    /// Per event kind: steps that sent one, and of those, steps that
    /// changed pixels (M100/T100.17: family (b)'s landing floors).
    by_kind: BTreeMap<EventKind, (usize, usize)>,
}

/// The shell's pinned test face, parsed once for every session.
fn face() -> std::sync::Arc<dyn fulgurite_shell::fonts::Fonts> {
    static FACE: std::sync::OnceLock<std::sync::Arc<fulgurite_shell::text::FontStack>> = std::sync::OnceLock::new();
    FACE.get_or_init(|| {
        let bytes: &'static [u8] = include_bytes!("fonts/DejaVuSans.ttf");
        std::sync::Arc::new(fulgurite_shell::text::FontStack::from_bytes(bytes, None).expect("the pinned face parses"))
    })
    .clone()
}

/// A gradient for `background-fill: 1` to name.
const FILLS: [fulgurite::style::Fill; 1] = [fulgurite::style::Fill::new(
    fulgurite::display::Stops::two(Color(220, 40, 40, 255), Color(40, 40, 220, 255)),
    fulgurite::display::GradShape::Linear { angle: 0.0 },
)];

/// The catalogue, built as its own tests build it.
fn catalogue_app() -> catalogue::CatApp {
    catalogue::CatApp { ui: catalogue::build() }
}

impl<A: App + 'static> Gate<A> {
    fn new(app: A, scale: f32, height: f32) -> Self {
        let (w, h) = ((WIDTH * scale).round() as u32, (height * scale).round() as u32);
        let mut host: Host<A> = Host::new(app, w, h);
        host.set_scale(scale);
        host.set_fills(&FILLS);
        let mut s = Local::from_host(host, "damage-covers", PAGE, Crashing);
        // The shell's pinned face, so text has glyphs a weight, a pitch and
        // an alignment can move, on every machine alike.
        s.set_fonts(Some(face()));
        let mut g = Gate { s, scale, w, h, last: Vec::new(), misses: BTreeMap::new(), steps: 0, canvas: Canvas::with_font(w, h, &*face()), prelude: "", posted: BTreeSet::new(), by_kind: BTreeMap::new() };
        g.settle();
        g.last = g.render();
        let bottom = g.s.host.states.iter().skip(1).map(|s| s.pos.y + s.size.h).fold(0.0f32, f32::max);
        assert!(bottom <= height + 0.01, "setup: the fixture reaches y={bottom}, past the {height} px window");
        g
    }

    fn rpc(&mut self, method: &str, params: Value) -> Value {
        let req = serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
        let r: Value = serde_json::from_str(&self.s.agent(&req, &mut Blind)).expect("the reply is JSON");
        assert!(r.get("error").is_none(), "{method} failed: {r}");
        r["result"].clone()
    }

    /// The agent's frame now: the `since` a step's damage is read from.
    fn cursor(&mut self) -> u64 {
        self.rpc("ui.lastChange", serde_json::json!({}))["frame"].as_u64().expect("ui.lastChange names its frame")
    }

    /// Pump until nothing is moving and no timer is due within a second, or
    /// the ceiling; each frame is handed to the journal as the window does.
    fn settle(&mut self) {
        for _ in 0..CEILING {
            let more = self.s.frame(16.0, self.w, self.h);
            self.s.agent_frame_done(Default::default());
            let due = self.s.next_deadline_ms().is_some_and(|d| d <= 1000.0);
            // As the window loop asks (`fulgurite-winit`): a frame that
            // left work for the next (an overlay settled after paint, focus
            // owed a move into it) draws again with no input.
            if !more && !due && !self.s.more_deferred() {
                return;
            }
        }
    }

    /// The whole frame, through the face the session shapes with, as the
    /// window's canvas draws it.
    fn render(&mut self) -> Vec<u8> {
        let c = &mut self.canvas;
        c.clear(PAGE);
        self.s.host.render(c);
        c.pixels.clone()
    }

    /// Judge what `apply` did: every pixel it changed must be inside the
    /// damage reported since.
    fn step(&mut self, key: &str, kind: &str, apply: impl FnOnce(&mut Self)) -> Judged {
        let since = self.cursor();
        self.posted.clear();
        apply(self);
        self.settle();
        let after = self.render();
        let dmg = self.rpc("ui.lastDamage", serde_json::json!({ "since": since }));
        assert_ne!(dmg["truncated"], true, "{key} on {kind}: the journal's history did not reach the step's start");
        let regions: Vec<[f32; 4]> = dmg["regions"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|r| {
                        let v = |k: usize| r[k].as_f64().unwrap_or(0.0) as f32;
                        let s = self.scale;
                        [(v(0) * s).floor() - 1.0, (v(1) * s).floor() - 1.0, (v(2) * s).ceil() + 1.0, (v(3) * s).ceil() + 1.0]
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut j = Judged { changed: 0, missed: 0, bbox: [u32::MAX, u32::MAX, 0, 0] };
        for (k, (a, b)) in self.last.chunks_exact(4).zip(after.chunks_exact(4)).enumerate() {
            if a == b {
                continue;
            }
            j.changed += 1;
            let (x, y) = ((k as u32 % self.w) as f32, (k as u32 / self.w) as f32);
            if !regions.iter().any(|r| x >= r[0] && x < r[2] && y >= r[1] && y < r[3]) {
                j.missed += 1;
                let b = &mut j.bbox;
                *b = [b[0].min(x as u32), b[1].min(y as u32), b[2].max(x as u32 + 1), b[3].max(y as u32 + 1)];
            }
        }
        self.last = after;
        self.steps += 1;
        for k in std::mem::take(&mut self.posted) {
            let e = self.by_kind.entry(k).or_insert((0, 0));
            e.0 += 1;
            e.1 += usize::from(j.changed > 0);
        }
        let e = self.misses.entry((key.to_owned(), kind.to_owned())).or_insert((0, 0, None));
        e.0 += j.changed;
        e.1 += j.missed;
        if j.missed > 0 {
            e.2 = hull(e.2, Some(j.bbox));
        }
        j
    }

    /// The kinds of the catalogue's table, each with the first node of it.
    fn kinds(&self) -> Vec<(&'static str, usize)> {
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for i in 0..<A::Tree as Widget>::NODE_COUNT {
            let k = Node::node(self.s.host.app.tree(), i).kind_name();
            if seen.insert(k) {
                out.push((k, i));
            }
        }
        out
    }

    fn sheet(&mut self, src: &str) {
        let src = &format!("{}\n{src}", self.prelude);
        let rules = fulgurite_shell::lss::load_str("damage_covers.lss", src, None)
            .unwrap_or_else(|e| panic!("setup: the step's sheet does not parse: {e}\n{src}"));
        // The rules live for the session, as an application's do.
        let rules: &'static [fulgurite::Rule] = Box::leak(rules.into_boxed_slice());
        self.s.host.set_stylesheet(rules);
    }

    fn centre(&self, i: usize) -> Option<(f32, f32)> {
        let st = self.s.host.states.get(i)?;
        (st.size.w > 0.0 && st.size.h > 0.0).then(|| (st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0))
    }

    fn post(&mut self, ev: Event) {
        self.posted.insert(ev.kind());
        Session::post(&mut self.s, ev);
    }
}

/// A property's two values, and why it may change no pixel here.
struct Prop {
    key: String,
    decl: &'static str,
    a: &'static str,
    b: &'static str,
    /// Why no step of it may change a pixel in this gate, if so.
    exempt: Option<&'static str>,
    /// Declarations before it that give it something to act on: a box too
    /// small for its text or content, or a main axis with room to spare.
    room: &'static str,
}

/// **Every `.lss` property, two values each**, from the table the parser
/// lowers with. A `Takes` added to the table fails this `match` until it
/// has values.
fn props() -> Vec<Prop> {
    use fulgurite_lss::lower::Takes as T;
    let mut out = Vec::new();
    for p in fulgurite_lss::lower::PROPERTIES {
        let (a, b, exempt): (&str, &str, Option<&str>) = match p.takes {
            T::Length => ("140px", "60px", None),
            T::Edges => ("2px", "10px 4px", None),
            T::Px => ("2px", "12px", None),
            T::Edge => ("2px", "9px", None),
            T::MarginEdges | T::MarginEdge => (
                "2px",
                "10px",
                (!fulgurite::ops::HONOURS_MARGIN).then_some("the core's `margin` feature is off in this build: no kind honours a margin"),
            ),
            T::Limit => {
                if p.name.starts_with("min") {
                    ("20px", "160px", None)
                } else {
                    ("400px", "30px", None)
                }
            }
            T::Ratio => ("auto", "4 / 1", None),
            T::Justify => ("start", "end", None),
            T::LineGap => ("2px", "12px", None),
            T::Align => (
                "start",
                "end",
                (p.name == "align-self" && !fulgurite::ops::HONOURS_ALIGN_SELF)
                    .then_some("a parent honours `align-self` only with the core's `margin` feature, off in this build"),
            ),
            T::BoxOverflow => ("visible", "clip", None),
            T::Bool => {
                if p.name == "visible" {
                    ("true", "false", None)
                } else {
                    ("false", "true", None)
                }
            }
            T::Cursor => ("default", "pointer", Some("a cursor is read off the hovered node by the window, and draws nothing")),
            T::Byte => {
                if p.name == "focus-ring" {
                    ("2px", "6px", Some("the ring is drawn only round keyboard focus, which family (b) and (c) set"))
                } else {
                    ("1px", "5px", None)
                }
            }
            T::Colour => ("#204080ff", "#c03020ff", None),
            T::Weight => ("400", "800", Some("the pinned stack has one face, so every weight draws the same glyphs")),
            T::BoxShadow => continue,
            T::Dim => ("0.1", "0.6", Some("a dim shades a hovered or pressed node, and this family neither hovers nor presses")),
            T::LineHeight => ("1", "2", None),
            T::Index => ("0", "1", None),
            T::Overflow => ("wrap", "ellipsis", None),
            T::TextAlign => ("start", "end", None),
            T::TextDecoration => ("none", "underline", None),
            T::Millis => ("0ms", "300ms", Some("a duration is read when a pointer bit flips, and changes no frame by itself")),
            T::Opacity => (
                "1",
                "0.4",
                (!fulgurite::ops::HONOURS_OPACITY).then_some("the core's `opacity` feature is off in this build: no kind fades"),
            ),
            T::Number => continue,
        };
        let room = match p.takes {
            T::Overflow => "width: 24px;",
            T::BoxOverflow => "height: 12px; width: 40px;",
            T::Justify => "width: fill; height: 160px;",
            T::LineGap => "width: 90px;",
            _ => "",
        };
        out.push(Prop { key: p.name.to_owned(), decl: p.name, a, b, exempt, room });
        if p.role_setter.is_some() {
            out.push(Prop { key: format!("{}:role", p.name), decl: p.name, a: "#204080ff", b: "$accent", exempt: None, room: "" });
        }
    }
    // `box-shadow` is three setters (`ALSO`): each moved alone.
    // With no offset, so a repeater row's shadow stays inside its band
    // and its spread past it is the row's alone to report (M99/T99.3); an
    // offset one crosses into the next band and is the repeater's own.
    out.push(Prop { key: "box-shadow:spread".into(), decl: "box-shadow", a: "0px 0px 4px rgb(0 0 0 / 40%)", b: "0px 0px 16px rgb(0 0 0 / 40%)", exempt: None, room: "" });
    out.push(Prop { key: "box-shadow:offset".into(), decl: "box-shadow", a: "0px 2px 8px rgb(0 0 0 / 40%)", b: "12px 12px 8px rgb(0 0 0 / 40%)", exempt: None, room: "" });
    out.push(Prop { key: "box-shadow:colour".into(), decl: "box-shadow", a: "0px 2px 8px rgb(0 0 0 / 40%)", b: "0px 2px 8px rgb(200 0 0 / 80%)", exempt: None, room: "" });
    out
}

/// What makes each property able to show on a kind: a fill, a border, a
/// shadow and a text colour.
const BASE: &str = "background: #e0e4ecff; border-width: 2px; border-color: #405060ff; box-shadow: 0px 2px 6px rgb(0 0 0 / 40%); color: #202020ff;";

/// **What the catalogue cannot exhibit** (rule 16), in a fixture of its
/// own: a derived column with room on its main axis (`justify-content`; the
/// catalogue's root has a `Spacer` that takes all of it), a derived wrap of
/// several lines (`row-gap`; no catalogue container wraps), and a derived
/// row whose children have room across it (`align-self`).
#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Justified {
    a: fulgurite_widgets::ops::Label<String>,
    b: fulgurite_widgets::ops::Label<String>,
}

#[derive(fulgurite::StaticTree, Default)]
#[widget(wrap, spacing = 4.0)]
struct Wrapped {
    a: fulgurite_widgets::ops::Label<String>,
    b: fulgurite_widgets::ops::Label<String>,
    c: fulgurite_widgets::ops::Label<String>,
    d: fulgurite_widgets::ops::Label<String>,
}

#[derive(fulgurite::StaticTree, Default)]
#[widget(row, spacing = 4.0)]
struct Aligned {
    a: fulgurite_widgets::ops::Label<String>,
    b: fulgurite_widgets::ops::Fixed,
}

/// A derived row, as a repeater's template and once in the table, so the
/// property steps reach its kind: a derived container paints its own
/// shadow, where a `Label` paints none.
#[derive(fulgurite::StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Cell {
    l: fulgurite_widgets::ops::Label<String>,
}

#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Extra {
    justified: Justified,
    wrapped: Wrapped,
    aligned: Aligned,
    /// A scroller with somewhere to scroll, in a box narrower than the
    /// window, so its thumb is outside its content's box: the catalogue's
    /// holds one line.
    scroll: fulgurite_widgets::ScrollView<fulgurite_widgets::ops::Label<String>>,
    /// A repeater with fewer rows than its box holds, so a row's ink past
    /// its band (a shadow below the last row) lands in no row's band: the
    /// catalogue's repeaters fill their boxes, where every band changes
    /// together and covers it.
    rows: fulgurite::repeat::Repeat<Cell, ()>,
    cell: Cell,
    /// A repeater with many more rows than its box, which it materialises
    /// past the box and clips: the over-report control's subject.
    long: fulgurite::repeat::Repeat<Cell, ()>,
}

fn bind_row(c: &mut Cell, i: usize, _: &()) {
    fulgurite::bind::format_into(&mut c.l, format_args!("row {i}"));
}

#[derive(fulgurite::App, Default)]
struct ExtraApp {
    #[tree]
    ui: Extra,
}

fn extra_app() -> ExtraApp {
    let mut app = ExtraApp::default();
    for (l, t) in [(&mut app.ui.justified.a, "top"), (&mut app.ui.justified.b, "below")] {
        l.set(t.into());
    }
    for (l, t) in [(&mut app.ui.wrapped.a, "one"), (&mut app.ui.wrapped.b, "two"), (&mut app.ui.wrapped.c, "three"), (&mut app.ui.wrapped.d, "four")] {
        l.set(t.into());
    }
    app.ui.aligned.a.set("short".into());
    app.ui.scroll.content.set("one\ntwo\nthree\nfour\nfive\nsix\nseven\neight".into());
    app.ui.aligned.b = fulgurite_widgets::ops::Fixed { w: 20.0, h: 80.0 };
    app.ui.rows = fulgurite::repeat::Repeat::new(2, 24.0, bind_row);
    app.ui.cell.l.set("cell".into());
    app.ui.long = fulgurite::repeat::Repeat::new(40, 24.0, bind_row);
    app
}

/// The extra fixture, its scroller given a box smaller than its content.
fn extra_gate(scale: f32) -> Gate<ExtraApp> {
    let mut g = Gate::new(extra_app(), scale, 400.0);
    g.prelude = "scrollview { height: 40px; width: 120px; } repeat { height: 80px; } cell { height: 24px; }";
    g.sheet("");
    g.settle();
    g.last = g.render();
    g
}

/// Family (a) over the properties `pick` keeps, on one fixture: each from
/// its first value to its second on every node of one kind, kind by kind.
fn properties<A: App + 'static>(
    g: &mut Gate<A>,
    pick: &impl Fn(usize) -> bool,
    per: &mut BTreeMap<String, (usize, usize)>,
) {
    let kinds = g.kinds();
    let props: Vec<Prop> = props().into_iter().enumerate().filter(|(n, _)| pick(*n)).map(|(_, p)| p).collect();
    for (kind, _) in &kinds {
        for p in &props {
            let a = format!("{kind} {{ {BASE} {} {}: {}; }}", p.room, p.decl, p.a);
            let b = format!("{kind} {{ {BASE} {} {}: {}; }}", p.room, p.decl, p.b);
            g.step(&p.key, kind, |g| g.sheet(&a));
            let j = g.step(&p.key, kind, |g| g.sheet(&b));
            let e = per.entry(p.key.clone()).or_default();
            e.0 += 1;
            e.1 += usize::from(j.changed > 0);
        }
    }
    g.step("reset", "Ui", |g| g.sheet(""));
}

fn properties_at(scale: f32, chunk: usize, of: usize) {
    let pick = |n: usize| n % of == chunk;
    let mut per = BTreeMap::new();
    let mut cat = Gate::new(catalogue_app(), scale, HEIGHT);
    properties(&mut cat, &pick, &mut per);
    let mut extra = extra_gate(scale);
    properties(&mut extra, &pick, &mut per);
    let mine: Vec<Prop> = props().into_iter().enumerate().filter(|(n, _)| pick(*n)).map(|(_, p)| p).collect();
    let (kc, ke) = (cat.kinds().len(), extra.kinds().len());
    println!(
        "damage-covers (a) properties at scale {scale}: the catalogue's {kc} kinds and the extra fixture's {ke}, every node of each; properties {} of {} (chunk {chunk} of {of}); {} steps; features: margin {}, opacity {}, align-self {}, rich-style (std)",
        mine.len(),
        props().len(),
        cat.steps + extra.steps,
        fulgurite::ops::HONOURS_MARGIN,
        fulgurite::ops::HONOURS_OPACITY,
        fulgurite::ops::HONOURS_ALIGN_SELF,
    );
    let mut misses = std::mem::take(&mut cat.misses);
    merge(&mut misses, std::mem::take(&mut extra.misses));
    let mut bad = verdict("(a)", scale, &misses);
    for p in &mine {
        let (steps, changed) = per.get(&p.key).copied().unwrap_or_default();
        println!("  property {}: steps {steps}, steps that changed pixels {changed} (bound >= 1){}", p.key, p.exempt.map_or(String::new(), |w| format!(", exempt: {w}")));
        if p.exempt.is_none() && changed == 0 {
            bad.push(format!("(a) property {}: no step changed a pixel, so the gate proved nothing about it", p.key));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Family (b)'s steps for one kind of event, or why it reaches no node.
/// **Exhaustive**: a kind added in core does not compile here until it is
/// decided.
fn event_steps(k: EventKind) -> Result<&'static str, &'static str> {
    use EventKind as E;
    match k {
        E::PointerDown | E::PointerUp | E::PointerMove | E::PointerLeft | E::PointerCancel => Ok("pointer"),
        E::Hover => Err("synthesised by dispatch from a PointerMove, which the pointer steps send"),
        E::Scroll => Ok("wheel"),
        E::Key | E::Text | E::Modifiers => Ok("keys"),
        E::Focus => Ok("window"),
        E::Leave => Ok("window"),
        E::ScrollEnd => Ok("wheel"),
        E::Linger => Err("posted by the host's own hover timer after a still pointer, which the pointer steps' settle runs"),
        E::Reveal => Err("offered by the framework's reveal to a scroller, never posted by a window"),
        E::Touch => Ok("touch"),
        E::Action => Ok("actions"),
        E::Visibility => Ok("window"),
        E::ContextRequest => Ok("pointer"),
        E::Menu => Ok("window"),
        E::Theme => Ok("window"),
        E::Navigate => Ok("window"),
    }
}

/// **The event kinds family (b) sends that may change no pixel here**, each
/// with why (M100/T100.17, family (a)'s rule for events). Every other
/// decided kind must change pixels on at least one step of every chunk;
/// a kind listed here that does change pixels in a chunk is refused, so the
/// list cannot outlive its reason.
const NO_PIXELS: &[(EventKind, &str)] = &[
    (EventKind::Scroll, "the catalogue's scrollers hold all their content at its layout, so a wheel moves nothing; `chain_at`'s `Scroll:overflowing` wheels an overflowing one and asserts it moved"),
    (EventKind::ScrollEnd, "it ends a scroll gesture, and nothing in the catalogue scrolls (as `Scroll`) or flings"),
    (EventKind::Leave, "the window's leave comes after `PointerLeft` has cleared the hover, which leaves it nothing to change"),
    (EventKind::Visibility, "a window hidden and shown again draws the frame it drew"),
    (EventKind::Menu, "the catalogue's application has no menu, so no entry answers id 1"),
    (EventKind::Theme, "the catalogue's application keeps its own palette; a system theme reaches only an application that asks for it"),
    (EventKind::Navigate, "the catalogue's application has no navigation hook, and the request reaches no node"),
];

/// Every key, by kind, for the key steps. Exhaustive over [`KeyKind`].
fn key_of(k: KeyKind) -> Key {
    match k {
        KeyKind::Enter => Key::Enter,
        KeyKind::Space => Key::Space,
        KeyKind::Escape => Key::Escape,
        KeyKind::Tab => Key::Tab,
        KeyKind::Backspace => Key::Backspace,
        KeyKind::Delete => Key::Delete,
        KeyKind::Left => Key::Left,
        KeyKind::Right => Key::Right,
        KeyKind::Up => Key::Up,
        KeyKind::Down => Key::Down,
        KeyKind::Home => Key::Home,
        KeyKind::End => Key::End,
        KeyKind::PageUp => Key::PageUp,
        KeyKind::PageDown => Key::PageDown,
        KeyKind::Insert => Key::Insert,
        KeyKind::Char => Key::Char('a'),
        KeyKind::F => Key::F(2),
        KeyKind::Menu => Key::Menu,
    }
}

/// Every action, by kind, for the action steps. Exhaustive over
/// [`ActionKind`].
fn action_of(k: ActionKind) -> Action {
    match k {
        ActionKind::Default => Action::Default,
        ActionKind::Increment => Action::Increment,
        ActionKind::Decrement => Action::Decrement,
        ActionKind::SetValue => Action::SetValue(0.5),
        ActionKind::Expand => Action::Expand,
        ActionKind::Collapse => Action::Collapse,
        ActionKind::Focus => Action::Focus,
        ActionKind::ContextMenu => Action::ContextMenu,
        ActionKind::ScrollPage => Action::ScrollPage { dx: 0, dy: 1 },
    }
}

/// Every step name the gate can take, for [`known_entries_name_real_steps`].
fn step_names() -> BTreeSet<String> {
    let mut out: BTreeSet<String> = props().into_iter().map(|p| p.key).collect();
    for n in [
        "reset", "PointerMove", "PointerDown", "PointerUp", "PointerCancel", "PointerDown:secondary", "PointerUp:secondary",
        "ContextRequest", "PointerLeft", "Scroll", "Scroll:x", "ScrollEnd", "Scroll:back", "Touch:begin", "Touch:end", "Key:Tab",
        "Text", "Focus", "Leave", "Visibility", "Menu", "Theme", "Key:Tab:chain", "Action:Focus:chain", "Scroll:overflowing", "Key:Enter:overlay", "Key:Escape:overlay", "palette",
    ] {
        out.insert(n.into());
    }
    out.extend(ActionKind::ALL.iter().map(|k| format!("Action:{k:?}")));
    out.extend(KeyKind::ALL.iter().map(|k| format!("Key:{k:?}")));
    out
}

fn kind_at<A: App + 'static>(g: &Gate<A>, i: usize) -> &'static str {
    Node::node(g.s.host.app.tree(), i).kind_name()
}

/// Family (b): every decided event kind, to every node with a box. Each
/// node starts from a fresh session, so one node's state does not decide
/// what the next one's steps can show.
fn events_at(scale: f32, chunk: usize, of: usize) {
    let applies: BTreeSet<&str> = EventKind::ALL.iter().filter_map(|&k| event_steps(k).ok()).collect();
    let skipped: Vec<_> = EventKind::ALL.iter().filter_map(|&k| event_steps(k).err().map(|w| (k, w))).collect();
    let n = <catalogue::Ui as Widget>::NODE_COUNT;
    let mut all = Misses::new();
    let mut steps = 0;
    let (mut boxed, mut focused) = (0, 0);
    let mut by_kind: BTreeMap<EventKind, (usize, usize)> = BTreeMap::new();
    // Chunked by kind, so every node of one kind is judged in one test and
    // a `KNOWN` entry that stops missing is seen to.
    let kinds: Vec<&str> = Gate::new(catalogue_app(), scale, HEIGHT).kinds().into_iter().map(|(k, _)| k).collect();
    let mine = |i: usize| -> bool {
        let k = Node::node(&catalogue::build(), i).kind_name();
        kinds.iter().position(|&n| n == k).is_some_and(|p| p % of == chunk)
    };
    let nodes: Vec<usize> = (0..n).filter(|&i| mine(i)).collect();
    for &i in &nodes {
        let mut g = Gate::new(catalogue_app(), scale, HEIGHT);
        let Some((x, y)) = g.centre(i) else { continue };
        let kind = kind_at(&g, i);
        boxed += 1;
        if applies.contains("keys") {
            // Focus it by the platform's action, then make focus visible as
            // a keyboard would, so the ring is drawn. First, on a fresh
            // session, so nothing but the action can have focused it
            // (M100/T100.17: a press earlier focused it too, and a no-op
            // `Action::Focus` left every key step running).
            g.step("Action:Focus", kind, |g| {
                g.post(Event::Action { node: i as u32, action: Action::Focus });
            });
            if g.s.host.input.focus == Some(i as u32) {
                focused += 1;
                g.step("Key:Tab", kind, |g| {
                    g.post(Event::Modifiers(Mods::SHIFT));
                    g.post(Event::Key { key: Key::Tab, down: true });
                    g.post(Event::Key { key: Key::Tab, down: false });
                    g.post(Event::Modifiers(Mods::NONE));
                });
                g.step("Key:Tab", kind, |g| {
                    g.post(Event::Key { key: Key::Tab, down: true });
                    g.post(Event::Key { key: Key::Tab, down: false });
                });
                for &kk in KeyKind::ALL {
                    if kk == KeyKind::Tab {
                        continue;
                    }
                    let key = format!("Key:{kk:?}");
                    g.step(&key, kind, |g| {
                        g.post(Event::Key { key: key_of(kk), down: true });
                        g.post(Event::Key { key: key_of(kk), down: false });
                    });
                }
                g.step("Text", kind, |g| g.post(Event::Text { ch: 'x' }));
            }
        }
        if applies.contains("pointer") {
            g.step("PointerMove", kind, |g| g.post(Event::PointerMove { x, y }));
            g.step("PointerDown", kind, |g| g.post(Event::down(x, y)));
            g.step("PointerUp", kind, |g| g.post(Event::up(x, y)));
            g.step("PointerDown", kind, |g| g.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 }));
            g.step("PointerCancel", kind, |g| g.post(Event::PointerCancel { x, y }));
            // The request before the secondary press, which opens what it
            // opens too: after it, the request would land inside the open
            // menu and its own effect would never be shown (M100/T100.17).
            g.step("ContextRequest", kind, |g| g.post(Event::ContextRequest { x, y }));
            g.step("Key:Escape", kind, |g| {
                g.post(Event::Key { key: Key::Escape, down: true });
                g.post(Event::Key { key: Key::Escape, down: false });
            });
            g.step("PointerDown:secondary", kind, |g| g.post(Event::PointerDown { x, y, button: PointerButton::Right, clicks: 1 }));
            g.step("PointerUp:secondary", kind, |g| g.post(Event::PointerUp { x, y, button: PointerButton::Right }));
            g.step("Key:Escape", kind, |g| {
                g.post(Event::Key { key: Key::Escape, down: true });
                g.post(Event::Key { key: Key::Escape, down: false });
            });
            g.step("PointerLeft", kind, |g| g.post(Event::PointerLeft));
        }
        if applies.contains("wheel") {
            g.step("PointerMove", kind, |g| g.post(Event::PointerMove { x, y }));
            g.step("Scroll", kind, |g| g.post(Event::Scroll { x, y, dx: Pan::ZERO, dy: -40.0 }));
            g.step("Scroll:x", kind, |g| g.post(Event::Scroll { x, y, dx: Pan::from_px(-40.0), dy: 0.0 }));
            g.step("ScrollEnd", kind, |g| g.post(Event::ScrollEnd));
            g.step("Scroll:back", kind, |g| g.post(Event::Scroll { x, y, dx: Pan::from_px(40.0), dy: 40.0 }));
        }
        if applies.contains("touch") {
            g.step("Touch:begin", kind, |g| g.post(Event::Touch { id: 1, x, y, phase: TouchPhase::Begin }));
            g.step("Touch:end", kind, |g| g.post(Event::Touch { id: 1, x, y, phase: TouchPhase::End }));
        }
        if applies.contains("actions") {
            for &ak in ActionKind::ALL {
                let a = action_of(ak);
                g.step(&format!("Action:{ak:?}"), kind, |g| g.post(Event::Action { node: i as u32, action: a }));
            }
        }
        if applies.contains("window") {
            g.step("Focus", kind, |g| g.post(Event::Focus { gained: false }));
            g.step("Focus", kind, |g| g.post(Event::Focus { gained: true }));
            g.step("Leave", kind, |g| g.post(Event::Leave));
            g.step("Visibility", kind, |g| g.post(Event::Visibility { visible: false }));
            g.step("Visibility", kind, |g| g.post(Event::Visibility { visible: true }));
            g.step("Menu", kind, |g| g.post(Event::Menu { id: 1, from: fulgurite::menu::MenuSource::App }));
            g.step("Theme", kind, |g| g.post(Event::Theme { dark: true }));
            g.step("Navigate", kind, |g| g.post(Event::Navigate { forward: false }));
        }
        steps += g.steps;
        merge(&mut all, std::mem::take(&mut g.misses));
        for (k, (n, c)) in std::mem::take(&mut g.by_kind) {
            let e = by_kind.entry(k).or_insert((0, 0));
            e.0 += n;
            e.1 += c;
        }
    }
    println!(
        "damage-covers (b) events at scale {scale}, nodes {} of {n}, kinds {} of {} (chunk {chunk} of {of}, by kind), {steps} steps",
        nodes.len(),
        kinds.iter().enumerate().filter(|(p, _)| p % of == chunk).count(),
        kinds.len()
    );
    for (k, w) in &skipped {
        println!("  {k:?}: not sent: {w}");
    }
    // **Landing floors** (M100/T100.17, R-o-gates-5): a step that never
    // landed changes no pixel and misses none, so the coverage verdict
    // alone passed a no-op `Action::Focus` and a key family never sent.
    println!("  nodes with a box {boxed} of {} (floor 1), nodes focused by `Action::Focus` {focused} (floor 1)", nodes.len());
    let mut bad = Vec::new();
    if boxed == 0 {
        bad.push(format!("(b) chunk {chunk} at scale {scale}: no node has a box -- nothing was sent"));
    }
    if focused == 0 {
        bad.push(format!("(b) chunk {chunk} at scale {scale}: nodes focused 0 -- `Action::Focus` focused nothing, so no key, Tab or text step ran"));
    }
    for &k in EventKind::ALL {
        let Ok(group) = event_steps(k) else { continue };
        let (n, c) = by_kind.get(&k).copied().unwrap_or((0, 0));
        let exempt = NO_PIXELS.iter().find(|(e, _)| *e == k).map(|(_, w)| *w);
        println!("  {k:?} ({group}): steps {n} (floor 1), steps that changed pixels {c} (floor 1{})", if exempt.is_some() { ", exempt" } else { "" });
        if n == 0 {
            bad.push(format!("(b) chunk {chunk} at scale {scale}: {k:?} is decided into `{group}` and no step sent one -- send it, or decide it `Err` with why"));
        }
        match exempt {
            None if c == 0 && n > 0 => bad.push(format!("(b) chunk {chunk} at scale {scale}: steps that changed pixels 0 for {k:?} over {n} steps -- its steps never landed, or list it in `NO_PIXELS` with why")),
            Some(_) if c > 0 => bad.push(format!("(b) chunk {chunk} at scale {scale}: {k:?} is in `NO_PIXELS` and changed pixels on {c} steps -- drop the entry")),
            _ => {}
        }
    }
    bad.extend(verdict("(b)", scale, &all));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Family (b)'s chain and overlay steps and family (c): a Tab through the
/// whole focus chain with focus visible, a control's overlay opened and
/// closed under its ring, and a palette change under it.
/// T99.2's control, both directions: Tabs that move a drawn ring report a
/// `"focusRing"` entry, and the same Tabs with every kind's `focus-ring` at
/// 0 (nothing drawn) report none, so the entry is the ring and not the Tab.
fn ring_entries(zero: bool) -> (usize, usize) {
    let mut g = Gate::new(catalogue_app(), 1.0, HEIGHT);
    if zero {
        let sheet: String = g.kinds().iter().map(|(k, _)| format!("{k} {{ focus-ring: 0px; }}\n")).collect();
        g.sheet(&sheet);
        g.settle();
    }
    let since = g.cursor();
    let mut moved = 0;
    for _ in 0..6 {
        let before = g.s.host.input.focus;
        g.post(Event::Key { key: Key::Tab, down: true });
        g.post(Event::Key { key: Key::Tab, down: false });
        g.settle();
        moved += usize::from(g.s.host.input.focus != before && g.s.host.input.focus_visible);
    }
    let changes = g.rpc("ui.lastChange", serde_json::json!({ "since": since }));
    let rings = changes["changed"].as_array().map_or(0, |a| a.iter().filter(|c| c["kind"] == "focusRing").count());
    (moved, rings)
}

#[test]
fn a_ring_is_reported_only_when_drawn() {
    let (moved, drawn) = ring_entries(false);
    let (moved0, undrawn) = ring_entries(true);
    println!("damage-covers ring control: {moved} visible focus moves -> {drawn} focusRing entries (bound >= 1); with focus-ring 0, {moved0} moves -> {undrawn} (bound 0)");
    assert!(moved >= 1 && moved0 >= 1, "setup: the Tabs moved no visible focus ({moved}, {moved0})");
    assert!(drawn >= 1, "a drawn ring that moved was not reported");
    assert_eq!(undrawn, 0, "a ring drawn at width 0 was reported as a change");
}

/// **The over-report control** (M99/T99.3): the gate's contract is one
/// way, so a node's ink taken without its own clips -- a repeater's rows,
/// materialised past its box and clipped to it -- passed it while the live
/// drive read a dragged grid's damage at 8.06x its box. A long repeater,
/// scrolled, whose own paint then changes (its background: the whole node
/// is damaged, as a dragged thumb damages a grid) must damage nothing
/// outside its box. The window is tall enough that the rows it
/// materialises past its box are inside the window, not cut by its edge.
#[test]
fn a_scrolled_repeater_damages_only_its_box() {
    let mut g = Gate::new(extra_app(), 1.0, 900.0);
    g.prelude = "scrollview { height: 40px; width: 120px; } repeat { height: 80px; } cell { height: 24px; }";
    g.sheet("");
    g.settle();
    g.last = g.render();
    let i = (0..<Extra as Widget>::NODE_COUNT).filter(|&i| kind_at(&g, i) == "repeat").last().expect("the extra fixture holds a long repeater");
    let st = g.s.host.states[i];
    let bx = [st.pos.x, st.pos.y, st.pos.x + st.size.w, st.pos.y + st.size.h];
    let (x, y) = g.centre(i).expect("the repeater has a box");
    let off = Node::scroll_offset(Node::node(g.s.host.app.tree(), i)).unwrap_or(0.0);
    g.post(Event::PointerMove { x, y });
    g.post(Event::Scroll { x, y, dx: Pan::ZERO, dy: -36.0 });
    g.settle();
    let moved = Node::scroll_offset(Node::node(g.s.host.app.tree(), i)).unwrap_or(0.0) - off;
    let since = g.cursor();
    g.sheet("repeat { background: #c0d0e0ff; }");
    g.settle();
    let dmg = g.rpc("ui.lastDamage", serde_json::json!({ "since": since }));
    let regions: Vec<[f64; 4]> = dmg["regions"].as_array().map_or(Vec::new(), |a| {
        a.iter().map(|r| [0, 1, 2, 3].map(|k| r[k].as_f64().unwrap_or(0.0))).collect()
    });
    // The rule styles the fixture's short repeater too, whose own box is
    // its own damage: a region is judged against the repeater it meets.
    let boxes: Vec<[f64; 4]> = (0..<Extra as Widget>::NODE_COUNT)
        .filter(|&k| kind_at(&g, k) == "repeat")
        .map(|k| {
            let s = g.s.host.states[k];
            [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h].map(f64::from)
        })
        .collect();
    let mut out = 0.0f64;
    for r in &regions {
        let inside = boxes
            .iter()
            .map(|b| (r[2].min(b[2]) - r[0].max(b[0])).max(0.0) * (r[3].min(b[3]) - r[1].max(b[1])).max(0.0))
            .fold(0.0f64, f64::max);
        out += (r[2] - r[0]) * (r[3] - r[1]) - inside;
    }
    println!("damage-covers over-report control: scrolled {moved} px; {} region(s), {out} px² outside the box of the repeater each meets (the long one {bx:?}; bound 0)", regions.len());
    assert!(moved != 0.0, "setup: the wheel did not scroll the long repeater");
    assert!(!regions.is_empty(), "setup: the scroll damaged nothing");
    assert!(out <= 0.0, "a scrolled repeater reported {out} px² of damage outside its own box: its ink ignored its clip");
}

fn chain_at(scale: f32) {
    let mut g = Gate::new(catalogue_app(), scale, HEIGHT);
    let mut tabs = 0;
    let mut seen = BTreeSet::new();
    let mut first_focus = None;
    loop {
        g.step("Key:Tab:chain", "Ui", |g| {
            g.post(Event::Key { key: Key::Tab, down: true });
            g.post(Event::Key { key: Key::Tab, down: false });
        });
        tabs += 1;
        let Some(f) = g.s.host.input.focus else { break };
        // Round to the first again, or a hang ceiling: a control may keep
        // focus over a Tab of its own (a range slider's second thumb).
        let first = *first_focus.get_or_insert(f);
        seen.insert(f);
        if (f == first && seen.len() > 1) || tabs > 300 {
            break;
        }
    }
    println!("damage-covers (b) chain at scale {scale}: {tabs} Tabs over {} focusable nodes (bound >= 20)", seen.len());
    assert!(seen.len() >= 20, "setup: the Tab chain reached {} nodes", seen.len());
    // A picker's trigger, in the Tab chain, opened and closed by keys.
    let picker = *seen
        .iter()
        .find(|&&f| kind_at(&g, f as usize) == "colorpicker")
        .expect("setup: no colour picker in the Tab chain");
    g.step("Action:Focus:chain", "colorpicker", |g| g.post(Event::Action { node: picker, action: Action::Focus }));
    let opened = g.step("Key:Enter:overlay", "colorpicker", |g| {
        g.s.host.input.focus_visible = true;
        g.post(Event::Key { key: Key::Enter, down: true });
        g.post(Event::Key { key: Key::Enter, down: false });
    });
    let overlays = g.s.host.open_overlays();
    println!("  overlay over a focused control: {overlays} open, {} px changed (bound >= 1 overlay)", opened.changed);
    assert!(overlays >= 1, "setup: Enter on the focused picker opened no overlay");
    g.step("Key:Escape:overlay", "colorpicker", |g| {
        g.post(Event::Key { key: Key::Escape, down: true });
        g.post(Event::Key { key: Key::Escape, down: false });
    });
    assert_eq!(g.s.host.open_overlays(), 0, "setup: Escape left the picker's popup open");
    // (c): the palette under a visible ring.
    let focus = g.s.host.input.focus;
    let dark = g.step("palette", "colorpicker", |g| g.s.host.set_palette(fulgurite::style::Palette::DARK));
    println!("  palette under focus {focus:?}, visible {}: {} px changed", g.s.host.input.focus_visible, dark.changed);
    assert!(focus.is_some() && g.s.host.input.focus_visible, "setup: no visible focus under the palette step");
    // A wheel over a scroller that has somewhere to go: the catalogue's
    // holds one line, so only the extra fixture's moves a thumb.
    let mut x = extra_gate(scale);
    let i = (0..<Extra as Widget>::NODE_COUNT).find(|&i| kind_at(&x, i) == "scrollview").expect("the extra fixture holds a scroller");
    let (sx, sy) = x.centre(i).expect("the scroller has a box");
    let content = x.s.host.states[i + 1];
    let before = content.pos.y;
    x.step("Scroll:overflowing", "scrollview", |g| {
        g.post(Event::PointerMove { x: sx, y: sy });
        g.post(Event::Scroll { x: sx, y: sy, dx: Pan::ZERO, dy: -40.0 });
    });
    let moved = x.s.host.states[i + 1].pos.y - before;
    println!("  wheel over an overflowing scroller: its content moved {moved} px (bound != 0)");
    assert!(moved != 0.0, "setup: the wheel did not scroll the extra fixture's scroller");
    let mut misses = std::mem::take(&mut g.misses);
    merge(&mut misses, std::mem::take(&mut x.misses));
    let bad = verdict("(b)/(c) chain", scale, &misses);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

const CHUNKS: usize = 4;

/// Every [`KNOWN`] entry names a step the gate takes, a kind one of its
/// fixtures holds, a scale it runs at and a finding: a typo would
/// otherwise excuse nothing and fail nowhere.
#[test]
fn known_entries_name_real_steps() {
    let steps = step_names();
    let kinds: BTreeSet<&str> = Gate::new(catalogue_app(), 1.0, HEIGHT)
        .kinds()
        .into_iter()
        .chain(extra_gate(1.0).kinds())
        .map(|(k, _)| k)
        .collect();
    println!("damage-covers KNOWN: {} entries over {} step names and {} kinds", KNOWN.len(), steps.len(), kinds.len());
    for (step, kind, scales, id) in KNOWN {
        assert!(steps.contains(*step), "KNOWN ({step}, {kind}): no step is named {step:?}");
        assert!(kinds.contains(kind), "KNOWN ({step}, {kind}): no fixture holds a {kind:?}");
        assert!((1..=3).contains(scales), "KNOWN ({step}, {kind}): scales {scales} is not 1, 2 or 3");
        assert!(id.starts_with("R-n-"), "KNOWN ({step}, {kind}): {id:?} names no finding");
    }
}

#[test]
fn properties_scale_1_a() {
    properties_at(1.0, 0, CHUNKS);
}
#[test]
fn properties_scale_1_b() {
    properties_at(1.0, 1, CHUNKS);
}
#[test]
fn properties_scale_1_c() {
    properties_at(1.0, 2, CHUNKS);
}
#[test]
fn properties_scale_1_d() {
    properties_at(1.0, 3, CHUNKS);
}
#[test]
fn properties_scale_2_a() {
    properties_at(2.0, 0, CHUNKS);
}
#[test]
fn properties_scale_2_b() {
    properties_at(2.0, 1, CHUNKS);
}
#[test]
fn properties_scale_2_c() {
    properties_at(2.0, 2, CHUNKS);
}
#[test]
fn properties_scale_2_d() {
    properties_at(2.0, 3, CHUNKS);
}
#[test]
fn events_scale_1_a() {
    events_at(1.0, 0, 2);
}
#[test]
fn events_scale_1_b() {
    events_at(1.0, 1, 2);
}
#[test]
fn events_scale_2_a() {
    events_at(2.0, 0, 2);
}
#[test]
fn events_scale_2_b() {
    events_at(2.0, 1, 2);
}
#[test]
fn chain_scale_1() {
    chain_at(1.0);
}
#[test]
fn chain_scale_2() {
    chain_at(2.0);
}


