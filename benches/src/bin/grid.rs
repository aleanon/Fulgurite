//! M29/T29.0 and T29.1: a spreadsheet-shaped tree, and the probe that
//! decides whether narrowing a binding's mark is worth building.
//!
//! **Why a new fixture.** The blast radius of `#[bind]` — one binding
//! writing one label makes `Host::pump_with` call `mark_all()` — was
//! measured on 901 synthetic nodes and reported as 9.7× on *layout*
//! (`docs/results-frame-and-types.md`, finding 14). Nothing in the tree
//! can say whether that matters in a frame: the tally is about twenty
//! nodes, and `just stages` drives 10 000 rows that are **virtualized**,
//! so they are not on the table and `#[bind]` never touches them.
//!
//! So this fixture has both halves, which is what
//! `docs/plan-damage-precision.md` §2.1 requires:
//!
//! - **thousands of table nodes** — the frozen grid, which is what a
//!   `mark_all` walks;
//! - **a virtualized body** through `Repeat`, because that is how a
//!   spreadsheet is really built;
//! - **one `#[bind]`-driven label on the table** — the formula bar. If
//!   the whole grid were virtualized a cell edit would never go through
//!   `#[bind]` at all and this would measure nothing;
//! - **varied text**, because shaping dominates a real frame and a
//!   fixture of one repeated string would flatter a layout-only win.
//!
//! **Four things a seven-lens review of M29 found wrong with the first
//! version of this file**, each of which had made a published number
//! mean something other than what it said:
//!
//! 1. **The body was virtualized by declaration only.** Nothing bounded
//!    the sheet, so a column child got `remaining_main.max(0.0)` = 0, the
//!    `Repeat` was laid out at 1400×0 and materialized **one** row of its
//!    five thousand. The stylesheet below gives both panes a height, and
//!    `window_len()` is now asserted rather than assumed.
//! 2. **Nothing shaped.** `Host::pump` measures with `BlockMetrics` — a
//!    fixed advance per byte — so the "varied text" was varied strings
//!    through a stand-in that cannot see them. It drives a real face now.
//! 3. **The "layout" column was layout + place**, because that is what
//!    `Host::timings` has always returned. `place` takes no `Changed`, so
//!    it is the one pass a narrower mark can never move; folded into
//!    layout it read as residue still to be removed.
//! 4. **Both arms wrote the bound value directly**, which is the one way
//!    a real application never changes it. `pump_with` calls `mark_all`
//!    for a *handled event* eighty lines before it asks `App::update`
//!    anything, so on the frame an actual click produces, the narrowing
//!    this milestone exists to build is already unreachable. `arm_c`
//!    measures that frame and the probe reports it beside the others.
//!
//! **And the fifth, from M38 (R6-F2): the `frame` column was not the
//! frame.** It is layout + place + paint + raster, and `pump_with` also
//! dispatches, drains, runs the bindings, cascades the arenas and closes
//! retention. Since M53/T53.0 every arm pumps through [`pump`], which
//! times the whole call, and each run prints the pump and its gap from
//! the stage sum, bounded at [`GAP_BOUND`] of the pump
//! (`docs/plan-frame-cost.md`). The binary exits non-zero when a run's
//! gap is over it.
//!
//! Run: `just grid`, or `cargo run --release -p benches --bin grid`

use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use fulgurite_widgets::ops::{Button, Label};
use fulgurite::repeat::Repeat;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, EventCtx, StaticTree, Widget};
use fulgurite::display::Color;
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite::cx::TextMeasure;
use fulgurite_shell::Host;

// ---- the frozen grid: table nodes ------------------------------------

/// Ten cells. 11 nodes.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 1.0)]
pub struct GridRow {
    #[widget_id("cell")]
    c0: Label<String>,
    c1: Label<String>,
    c2: Label<String>,
    c3: Label<String>,
    c4: Label<String>,
    c5: Label<String>,
    c6: Label<String>,
    c7: Label<String>,
    c8: Label<String>,
    c9: Label<String>,
}

/// Ten rows. 111 nodes.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 1.0)]
pub struct GridBlock {
    r0: GridRow,
    r1: GridRow,
    r2: GridRow,
    r3: GridRow,
    r4: GridRow,
    r5: GridRow,
    r6: GridRow,
    r7: GridRow,
    r8: GridRow,
    r9: GridRow,
}

/// Twenty blocks: 2 221 nodes of frozen grid.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 2.0)]
pub struct Sheet {
    b0: GridBlock,
    b1: GridBlock,
    b2: GridBlock,
    b3: GridBlock,
    b4: GridBlock,
    b5: GridBlock,
    b6: GridBlock,
    b7: GridBlock,
    b8: GridBlock,
    b9: GridBlock,
    b10: GridBlock,
    b11: GridBlock,
    b12: GridBlock,
    b13: GridBlock,
    b14: GridBlock,
    b15: GridBlock,
    b16: GridBlock,
    b17: GridBlock,
    b18: GridBlock,
    b19: GridBlock,
}

/// One scrolled row, off the table in an arena.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 1.0)]
pub struct BodyRow {
    a: Label<String>,
    b: Label<String>,
    c: Label<String>,
}

/// **Through `format_into`, not `set(format!(..))`** — M29/T29.5.
///
/// A repeater binds every materialized row on every frame, so a bind is
/// steady-state code. The obvious spelling heap-allocates once per row
/// per frame, which measured **10.8 µs** on this fixture's 18-row window
/// — eight times the framework's own cost for re-binding it. That is
/// what the first version of this file was measuring and attributing to
/// `Repeat::layout` (`docs/results-damage-precision.md` T29.5).
fn bind_body(row: &mut BodyRow, i: usize, _: &()) {
    use fulgurite::bind::format_into;
    format_into(&mut row.a, format_args!("r{i}"));
    format_into(&mut row.b, format_args!("{:.2}", i as f32 * 1.37));
    format_into(&mut row.c, format_args!("{}", if i.is_multiple_of(3) { "pending" } else { "ok" }));
}

/// The toolbar. **Its own container, and that is load-bearing:** a leaf
/// hanging directly off the root can never go stale, because any mark
/// anywhere dirties the root and a container lays out *all* its children.
/// The first version of this fixture put the formula bar there, and the
/// injection that marks the wrong subtree could not fail against it.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
pub struct TopBar {
    /// **The bound label, and it is on the table** — the property the
    /// fixture asserts before it measures anything.
    #[widget_id("formula")]
    formula: Label<String>,
    #[widget_id("status")]
    status: Label<String>,
    /// **The only honest way to change a bound value.** Every `#[bind]`
    /// in this workspace is written by a click handler, and a handled
    /// event marks the whole tree before `App::update` is consulted —
    /// so an arm that writes `cell` from outside measures a frame shape
    /// no interactive application produces. `arm_c` goes through here.
    #[widget_id("bump")]
    bump: Button<Grid>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 2.0)]
pub struct Ui {
    top: TopBar,
    /// **Bounded by the stylesheet**, so the body below it gets a
    /// viewport. Unbounded, this pane consumed the whole window and the
    /// repeater materialized one zero-height row.
    #[widget_id("sheet")]
    sheet: Sheet,
    #[widget_id("body")]
    body: Repeat<BodyRow, ()>,
}

#[derive(DeriveApp, Default)]
pub struct Grid {
    #[tree]
    ui: Ui,
    /// The formula bar's source: one value, one bound label. The prefix is
    /// empty except inside K81b's shaped pass ([`prefix`]).
    #[bind(ui.top.formula, "{1}= {0}", prefix())]
    cell: i64,
}

/// **K81b's content switch** — M81/T81.8 (`docs/plan-shaped-paint.md`,
/// "What building found", T81.7). Since K81a's response a `Complex` stack
/// lays a run with nothing to shape out by fontdue's whole-pixel path, so
/// this grid's Latin and digits have no subpixel phase and a K81b arm on
/// them counts nothing. With `--content shaped` the truetype pass turns this
/// on while it builds and edits its host: a Hebrew word goes before every
/// sheet cell and before the bound value each edit changes, so every edited
/// run goes through the shaper and its digits land on fractional pens. Off
/// everywhere else, so the timed arms, their byte-identity gates and the
/// split twin draw what they always drew.
static SHAPED_CONTENT: AtomicBool = AtomicBool::new(false);

/// The Hebrew word (`סכום`, "sum") and a space, or nothing.
fn prefix() -> &'static str {
    if SHAPED_CONTENT.load(Ordering::Relaxed) {
        "\u{5e1}\u{5db}\u{5d5}\u{5dd} "
    } else {
        ""
    }
}

const W: u32 = 1400;
const H: u32 = 900;
const ROWS: usize = 5000;
const ROW_H: f32 = 18.0;
/// The frozen pane's height. Bounded so the body gets the rest — see
/// `Ui::sheet`.
const SHEET_H: f32 = 560.0;
/// The scrolling body's viewport. Enough rows that `Repeat` is doing its
/// job rather than reporting a window of one.
const BODY_H: f32 = 300.0;
const PAGE: Color = Color(255, 255, 255, 255);

/// `cell += 1`, reached by a click. The handler writes **application
/// state**, not the tree; `#[bind]` turns that into the label. That is
/// the ordinary shape, and it is the shape on which `handled` has
/// already called `mark_all` by the time the binding runs.
fn on_bump(g: &mut Grid, _: &EventCtx) {
    g.cell += 1;
}

fn sheet_rules() -> Vec<Rule> {
    vec![
        Rule::new(Selector::Id("sheet"), Patch::new().height(Length::Fixed(SHEET_H))),
        Rule::new(Selector::Id("body"), Patch::new().height(Length::Fixed(BODY_H))),
    ]
}

fn app() -> Grid {
    let mut g = Grid::default();
    g.ui.top.status.set("Sheet1".into());
    g.ui.top.bump.label = "+";
    g.ui.top.bump.on_click = Some(on_bump);
    g.ui.body = Repeat::new(ROWS, ROW_H, bind_body);
    fill_sheet(&mut g.ui.sheet);
    g
}

/// The frozen pane's cell text, shared by the unsplit grid and its split
/// twin so the two draw the same sheet.
fn fill_sheet(sheet: &mut Sheet) {
    // Varied cell text: shaping is part of a real frame, and identical
    // strings would let the memo hide it.
    let mut n = 0usize;
    for b in [
        &mut sheet.b0, &mut sheet.b1, &mut sheet.b2, &mut sheet.b3,
        &mut sheet.b4, &mut sheet.b5, &mut sheet.b6, &mut sheet.b7,
        &mut sheet.b8, &mut sheet.b9, &mut sheet.b10, &mut sheet.b11,
        &mut sheet.b12, &mut sheet.b13, &mut sheet.b14, &mut sheet.b15,
        &mut sheet.b16, &mut sheet.b17, &mut sheet.b18, &mut sheet.b19,
    ] {
        for r in [
            &mut b.r0, &mut b.r1, &mut b.r2, &mut b.r3, &mut b.r4,
            &mut b.r5, &mut b.r6, &mut b.r7, &mut b.r8, &mut b.r9,
        ] {
            for c in [
                &mut r.c0, &mut r.c1, &mut r.c2, &mut r.c3, &mut r.c4,
                &mut r.c5, &mut r.c6, &mut r.c7, &mut r.c8, &mut r.c9,
            ] {
                n += 1;
                let p = prefix();
                c.set(match n % 5 {
                    0 => format!("{p}{:.2}", n as f32 * 0.37),
                    1 => format!("{p}Q{}", n % 4 + 1),
                    2 => format!("{p}{}", n * 7),
                    3 => format!("{p}—"),
                    _ => format!("{p}row {n}"),
                });
            }
        }
    }
}

// ---- M33/T33.4: the same grid, split ---------------------------------

/// **The grid's split twin** (`docs/plan-state-split.md` T33.4).
///
/// The tree types are duplicated only where a handler's state type
/// appears — `TopBar` carries `Button<Cell>` — and the handler-free sheet
/// and body are shared. The unsplit grid above stays: M29/T29.1's
/// recorded figures were measured on it, and its twin is what T29.6
/// measures a narrowed handled frame on.
mod split {
    use super::*;

    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 4.0)]
    pub struct TopBar {
        #[widget_id("formula")]
        pub formula: Label<String>,
        #[widget_id("status")]
        pub status: Label<String>,
        #[widget_id("bump")]
        pub bump: Button<Cell>,
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 2.0)]
    pub struct Ui {
        pub top: TopBar,
        #[widget_id("sheet")]
        pub sheet: Sheet,
        #[widget_id("body")]
        pub body: Repeat<BodyRow, ()>,
    }

    /// What `on_bump` may touch. The tree is not in here.
    #[derive(Default)]
    pub struct Cell {
        pub value: i64,
    }

    #[derive(DeriveApp, Default)]
    pub struct Grid {
        #[tree]
        pub ui: Ui,
        #[state]
        #[bind(ui.top.formula, value, "= {}")]
        pub cell: Cell,
    }

    pub fn app() -> Grid {
        let mut g = Grid::default();
        g.ui.top.status.set("Sheet1".into());
        g.ui.top.bump.label = "+";
        g.ui.top.bump.on_click = Some(|c: &mut Cell, _: &EventCtx| c.value += 1);
        g.ui.body = Repeat::new(ROWS, ROW_H, bind_body);
        fill_sheet(&mut g.ui.sheet);
        g
    }
}

// ---- M92/T92.62 (c): a value widget polled in `after_update` --------

/// **The split twin with a `Slider` beside the button** — R-g-api-3, the
/// arm D14 reopens a slider's change handler on (M57 recorded it not built).
///
/// A split application's handler cannot read the tree, and a `Slider` has
/// no handler at all (`Handlers::handler` answers `None`; the application
/// reads `value()`), so the only place its value can be copied into state
/// is `#[app(after_update)]` — and a hook that reports a change marks the
/// whole tree. The button beside it writes the same field through
/// `#[bind]` from a click. Both rows run on this one application, so the
/// two frames differ in who wrote the field and nothing else.
mod polled {
    use super::*;
    use fulgurite_widgets::Slider;

    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 4.0)]
    pub struct TopBar {
        #[widget_id("formula")]
        pub formula: Label<String>,
        #[widget_id("status")]
        pub status: Label<String>,
        #[widget_id("bump")]
        pub bump: Button<split::Cell>,
        #[widget_id("knob")]
        pub knob: Slider,
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 2.0)]
    pub struct Ui {
        pub top: TopBar,
        #[widget_id("sheet")]
        pub sheet: Sheet,
        #[widget_id("body")]
        pub body: Repeat<BodyRow, ()>,
    }

    #[derive(DeriveApp, Default)]
    #[app(after_update = poll)]
    pub struct Grid {
        #[tree]
        pub ui: Ui,
        #[state]
        #[bind(ui.top.formula, value, "= {}")]
        pub cell: split::Cell,
        /// The slider's value the hook last copied, so a click's write to
        /// `cell` is not undone by the next poll.
        pub seen: i64,
    }

    /// Copy the slider's value into the state when it moved. Whether it
    /// did, which marks the whole tree.
    fn poll(g: &mut Grid) -> bool {
        let v = (g.ui.top.knob.value() * 1000.0) as i64;
        if v == g.seen {
            return false;
        }
        g.seen = v;
        g.cell.value = v;
        true
    }

    pub fn app() -> Grid {
        let mut g = Grid::default();
        g.ui.top.status.set("Sheet1".into());
        g.ui.top.bump.label = "+";
        g.ui.top.bump.on_click = Some(|c: &mut split::Cell, _: &EventCtx| c.value += 1);
        g.ui.body = Repeat::new(ROWS, ROW_H, bind_body);
        fill_sheet(&mut g.ui.sheet);
        g
    }
}

type BoundedPolled = Host<polled::Grid, fulgurite::Incremental, fulgurite::Boundaries<16>>;

fn host_polled(m: &mut dyn TextMeasure) -> BoundedPolled {
    let mut h: BoundedPolled = Host::new(polled::app(), W, H);
    let mut rules = sheet_rules();
    rules.push(Rule::new(Selector::Id("knob"), Patch::new().width(Length::Fixed(400.0))));
    h.set_stylesheet(&rules);
    h.pump_with(m);
    h.pump_with(m);
    h
}

/// The centre of `#wid` in the polled twin.
/// **The same application with the slider's change handler** — M92/T92.72
/// (R-g-api-3): `Slider::on_change` writes the state's field, which the
/// binding presents narrowed. No hook. The arm `slider/polled` is read
/// against.
mod wired {
    use super::*;
    use fulgurite_widgets::Slider;

    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 4.0)]
    pub struct TopBar {
        #[widget_id("formula")]
        pub formula: Label<String>,
        #[widget_id("status")]
        pub status: Label<String>,
        #[widget_id("bump")]
        pub bump: Button<split::Cell>,
        #[widget_id("knob")]
        pub knob: Slider<split::Cell>,
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 2.0)]
    pub struct Ui {
        pub top: TopBar,
        #[widget_id("sheet")]
        pub sheet: Sheet,
        #[widget_id("body")]
        pub body: Repeat<BodyRow, ()>,
    }

    #[derive(DeriveApp, Default)]
    pub struct Grid {
        #[tree]
        pub ui: Ui,
        #[state]
        #[bind(ui.top.formula, value, "= {}")]
        pub cell: split::Cell,
    }

    pub fn app() -> Grid {
        let mut g = Grid::default();
        g.ui.top.status.set("Sheet1".into());
        g.ui.top.bump.label = "+";
        g.ui.top.bump.on_click = Some(|c: &mut split::Cell, _: &EventCtx| c.value += 1);
        g.ui.top.knob.on_change = Some(|c: &mut split::Cell, cx: &EventCtx| {
            if let Some(v) = fulgurite_widgets::slider::changed_to(cx) {
                c.value = (v * 1000.0) as i64;
            }
        });
        g.ui.body = Repeat::new(ROWS, ROW_H, bind_body);
        fill_sheet(&mut g.ui.sheet);
        g
    }
}

type BoundedWired = Host<wired::Grid, fulgurite::Incremental, fulgurite::Boundaries<16>>;

fn host_wired(m: &mut dyn TextMeasure) -> BoundedWired {
    let mut h: BoundedWired = Host::new(wired::app(), W, H);
    let mut rules = sheet_rules();
    rules.push(Rule::new(Selector::Id("knob"), Patch::new().width(Length::Fixed(400.0))));
    h.set_stylesheet(&rules);
    h.pump_with(m);
    h.pump_with(m);
    h
}

fn polled_centre(h: &BoundedPolled, wid: &str) -> (f32, f32) {
    let s = h.states[fulgurite::style::index_of_wid(<polled::Ui as Widget>::SUB_TABLE, wid).expect("the polled twin's id")];
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

// The twin is split, checked where it costs nothing.
const _: () = assert!(<split::Grid as fulgurite::event::App>::STATE_IS_SPLIT);

type BoundedSplit = Host<split::Grid, fulgurite::Incremental, fulgurite::Boundaries<16>>;

fn host_split(m: &mut dyn TextMeasure) -> BoundedSplit {
    let mut h: BoundedSplit = Host::new(split::app(), W, H);
    h.set_stylesheet(&sheet_rules());
    h.pump_with(m);
    h.pump_with(m);
    h
}

type Bounded = Host<Grid, fulgurite::Incremental, fulgurite::Boundaries<16>>;

/// The measurer the probe runs under.
///
/// **A real face, not `BlockMetrics`.** `Host::pump` measures with a
/// fixed advance per byte, which cannot see the difference between
/// "Q3" and "row 1417" beyond their lengths — so a fixture that varies
/// its text and then measures it with a stand-in has varied nothing.
/// `benches --bin bindings` names the same trap for the memo arms.
fn metrics() -> Box<dyn TextMeasure> {
    match FontStack::system() {
        Some(stack) => Box::new(FontMetrics::new(stack)),
        // Stated rather than silently substituted: a run with no system
        // font is measuring something else and its numbers do not
        // belong beside the published ones.
        None => {
            println!("!! no system font: falling back to BlockMetrics — NOT the published arm");
            Box::new(fulgurite::cx::BlockMetrics)
        }
    }
}

fn host(m: &mut dyn TextMeasure) -> Bounded {
    let mut h: Bounded = Host::new(app(), W, H);
    h.set_stylesheet(&sheet_rules());
    h.pump_with(m);
    h.pump_with(m);
    h
}

/// The whole `pump_with`, timed from outside — M53/T53.0 (R6-F2).
///
/// Every arm pumps through this, so the probe can print what a frame
/// actually costs beside the stage sum it used to publish as "the
/// frame". `Host::timings3` covers layout, place and paint; the pump
/// also dispatches, drains, runs the bindings, cascades the arenas and
/// closes retention, and none of that was in the sum
/// (`docs/plan-frame-cost.md` §1.1).
static PUMP_NS: AtomicU64 = AtomicU64::new(0);

fn pump<A: fulgurite::event::App>(
    h: &mut Host<A, fulgurite::Incremental, fulgurite::Boundaries<16>>,
    m: &mut dyn TextMeasure,
) {
    let t = Instant::now();
    h.pump_with(m);
    PUMP_NS.store(t.elapsed().as_nanos() as u64, Ordering::Relaxed);
}

/// The gap bound: the pump minus the stages published as its cost may be
/// at most this share of the pump. Five per cent, from
/// `docs/plan-frame-cost.md` T53.0; a stage nothing times shows up here.
const GAP_BOUND: f64 = 0.05;

/// One run's per-frame samples, and the line it prints — M53/T53.1.
///
/// Every column comes from `Host::stage_timings`, the host timing
/// itself, so a stage `pump_with` gains later is gap here rather than a
/// sum that silently goes stale (`docs/plan-frame-cost.md` §2.1). The
/// `stage3` column is what the table published as "the frame" until
/// T53.1 (layout + place + paint + raster), kept beside the new one so a
/// reader can see which figure an older citation used.
#[derive(Default)]
struct Samples {
    input: Vec<f64>,
    cascade: Vec<f64>,
    layout: Vec<f64>,
    place: Vec<f64>,
    paint: Vec<f64>,
    finish: Vec<f64>,
    raster: Vec<f64>,
    pump: Vec<f64>,
    gap: Vec<f64>,
    outer: Vec<f64>,
    px: Vec<f64>,
}

/// The medians of one run, in µs.
struct Run {
    input: f64,
    cascade: f64,
    layout: f64,
    place: f64,
    paint: f64,
    finish: f64,
    raster: f64,
    pump: f64,
    gap: f64,
    outer: f64,
    px: f64,
}

impl Samples {
    /// Read the frame `h` just pumped, then rasterise its damage.
    ///
    /// **Damage-bounded, as a host rasterises**: clear and render only
    /// what retention says changed. `Host::render` draws the whole list,
    /// which no shell does and which would inflate the frame this probe
    /// is judged against.
    fn record<A: fulgurite::event::App>(
        &mut self,
        h: &mut Host<A, fulgurite::Incremental, fulgurite::Boundaries<16>>,
        canvas: &mut Canvas,
    ) {
        let us = |ns: u64| ns as f64 / 1000.0;
        let st = h.stage_timings();
        self.input.push(us(st.input));
        self.cascade.push(us(st.cascade));
        self.layout.push(us(st.layout));
        self.place.push(us(st.place));
        self.paint.push(us(st.paint));
        self.finish.push(us(st.finish));
        self.pump.push(us(st.pump));
        self.gap.push(st.gap() as f64 / 1000.0);
        self.outer.push(us(PUMP_NS.load(Ordering::Relaxed)));
        let dmg = h.take_damage_for_age(1).clip_to([0.0, 0.0, W as f32, H as f32]);
        let t = Instant::now();
        match dmg {
            Some(area) => {
                canvas.clear_within(area, PAGE);
                canvas.render_within(&h.list, area);
                self.px.push(((area[2] - area[0]) * (area[3] - area[1])) as f64);
            }
            None => self.px.push(0.0),
        }
        self.raster.push(t.elapsed().as_nanos() as f64 / 1000.0);
    }

    fn run(mut self) -> Run {
        Run {
            input: med(&mut self.input),
            cascade: med(&mut self.cascade),
            layout: med(&mut self.layout),
            place: med(&mut self.place),
            paint: med(&mut self.paint),
            finish: med(&mut self.finish),
            raster: med(&mut self.raster),
            pump: med(&mut self.pump),
            gap: med(&mut self.gap),
            outer: med(&mut self.outer),
            px: med(&mut self.px),
        }
    }
}

impl Run {
    /// Layout + place + paint + raster: the old "frame" column.
    fn stage3(&self) -> f64 {
        self.layout + self.place + self.paint + self.raster
    }

    /// The whole pump plus the raster: the frame, since T53.1.
    fn frame(&self) -> f64 {
        self.pump + self.raster
    }

    fn print(&self, arm: &str) {
        println!(
            "{arm:<13} {:>7.2} {:>7.2} {:>7.2} {:>7.2} {:>7.2} {:>7.2} {:>7.2} {:>8.2} {:>8.2} {:>8.2} {:>7.2} {:>8.2} {:>9.0}",
            self.input,
            self.cascade,
            self.layout,
            self.place,
            self.paint,
            self.finish,
            self.raster,
            self.stage3(),
            self.pump,
            self.frame(),
            self.gap,
            self.outer,
            self.px,
        );
    }
}

/// One run of `iters` frames of `act`, as the probe loop in `main` does
/// it. Generic so the split twin (M29/T29.6) is measured by the same code
/// rather than a copy that could drift.
fn measure<A: fulgurite::event::App>(
    h: &mut Host<A, fulgurite::Incremental, fulgurite::Boundaries<16>>,
    iters: usize,
    m: &mut dyn TextMeasure,
    mut act: impl FnMut(&mut Host<A, fulgurite::Incremental, fulgurite::Boundaries<16>>, &mut dyn TextMeasure),
) -> Run {
    let mut canvas = Canvas::new(W, H);
    let mut s = Samples::default();
    for _ in 0..iters {
        act(h, m);
        s.record(h, &mut canvas);
    }
    s.run()
}

/// The median of `v`, which is sorted in place.
fn med(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// One frame of each arm. An arm returns nothing: `measure` reads each
/// frame's stages into `Samples`, which is what prints.
///
/// **Arm A** is what `#[bind]` does: the bound value changes, so
/// `App::update` writes the label and marks that label's node (since
/// M29/T29.3; before it the host marked everything, which `arm_forced`
/// now stands in for).
///
/// **Arm B** is the scaffold M29/T29.1 measures against: the same frame
/// content, reached by writing the label directly and marking only its
/// subtree. `App::update` then formats the same string the label already
/// holds, compares, writes nothing and reports `false` — so `mark_all`
/// never runs.
///
/// **Arm C is the frame an application actually produces**, and it is
/// the one the first version of this probe did not have. A click is
/// dispatched, a handler consumes it, and `pump_with` answers that in
/// `Host::mark_handled` — *before* it asks `App::update` anything. For
/// an unsplit application, which this grid is, that is `mark_all()`: its
/// handler may write any widget. So whatever the binding reports, the
/// tree is already fully marked, and the saving B measures is
/// unreachable. (A split application's handled event marks only the nodes
/// that consumed it, since M29/T29.6; the split twin below is that.) A and B differ in what they mark; C differs in **who
/// caused the change**, which is the variable that decides whether any
/// of this milestone is reachable at all.
fn arm_a(h: &mut Bounded, v: i64, m: &mut dyn TextMeasure) {
    h.app.cell = v;
    pump(h, m);
}

/// **The control, since M29/T29.3.** Arm A used to *be* the `mark_all`
/// frame, because `#[bind]` marked everything; now the binding marks its
/// own node, so arm A narrows and this arm forces what it used to do —
/// or the comparison would collapse into itself (the plan's T29.3
/// warning).
fn arm_forced(h: &mut Bounded, v: i64, m: &mut dyn TextMeasure) {
    h.app.cell = v;
    h.invalidate_all();
    pump(h, m);
}

fn arm_b(h: &mut Bounded, v: i64, m: &mut dyn TextMeasure) {
    h.app.cell = v;
    h.app.ui.top.formula.set(format!("= {v}"));
    assert!(h.invalidate("formula"), "setup: #formula is on the table");
    pump(h, m);
}

fn arm_c(h: &mut Bounded, at: (f32, f32), m: &mut dyn TextMeasure) {
    h.click(at.0, at.1);
    pump(h, m);
}

/// One wheel notch of one row down over the body — M92/T92.60
/// (R-g-close-31): the content moves against `dy`, so `-ROW_H` shows the
/// next row.
fn arm_s<A: fulgurite::event::App>(
    h: &mut Host<A, fulgurite::Incremental, fulgurite::Boundaries<16>>,
    at: (f32, f32),
    m: &mut dyn TextMeasure,
) {
    h.post(fulgurite::Event::Scroll { x: at.0, y: at.1, dx: fulgurite::event::Pan::ZERO, dy: -ROW_H });
    pump(h, m);
}

/// The centre of `#body`, from the laid-out state.
fn body_centre(st: &[fulgurite::NodeState], table: &[fulgurite::desc::NodeDesc]) -> (f32, f32) {
    let s = st[fulgurite::style::index_of_wid(table, "body").expect("#body must be on the table")];
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

/// The value the truetype pass's edit `k` writes: one to six digits, the
/// length changing every edit. **Not `1000 + k`**, which is what this pass
/// wrote until M81/T81.8: this face's digits share one advance, so twenty
/// four-digit values put every glyph of the formula bar on the same pens,
/// an edit could introduce no phase, and K81b's injection (twelve phases
/// instead of three) left the bound green at 3 misses over 1 new key. A
/// length that changes moves the run's other glyphs — in a right-to-left
/// line, the Hebrew word after the number — onto pens the screen has not
/// shown (`docs/results-text.md` M81/T81.8).
fn edit_value(k: u32) -> i64 {
    i64::from(k + 1) * 10i64.pow(k % 6)
}

/// K81b's key counter (M81/T81.8): the distinct (glyph, phase) keys a
/// display list draws on the surface, each run placed through the stack the
/// canvas paints with and phased in thirds **here** — `round(3·fract(x))`
/// past the floor, a fraction within a sixth of the next pixel going there
/// at the first third — rather than by `text::pen_of`, so the counter is
/// the decision and the renderer is what it checks.
struct K81bKeys {
    face: FontStack,
    scratch: fulgurite_shell::text::ShapeScratch,
    seen: std::collections::HashSet<(u32, u16, u8, u8)>,
    /// Runs this counter placed, and of those through the shaper.
    own: (u64, u64),
}

impl K81bKeys {
    fn new(face: FontStack) -> Self {
        K81bKeys { face, scratch: fulgurite_shell::text::ShapeScratch::new(), seen: Default::default(), own: (0, 0) }
    }

    /// Add every key the list draws on the surface; return how many the
    /// counter had not seen.
    fn screen(&mut self, list: &fulgurite::display::DisplayList) -> u64 {
        use fulgurite::display::Cmd;
        let before = fulgurite_shell::text::text_counters();
        let mut new = 0;
        for c in &list.cmds {
            let Cmd::Text { rect, text, size, weight, line_height, align, .. } = c else { continue };
            if rect[0] >= W as f32 || rect[1] >= H as f32 || rect[2] <= 0.0 || rect[3] <= 0.0 {
                continue;
            }
            self.face.place_run_into(&mut self.scratch, list.str_of(*text), *size, *weight, *line_height, *align, rect[2] - rect[0]);
            for p in self.scratch.placed() {
                let key = p.key;
                let x = rect[0] + p.x;
                let (gx, phase) = if key.phase == 0 {
                    (x.round(), 0)
                } else {
                    let k = ((x - x.floor()) * 3.0).round() as u8;
                    if k >= 3 { (x.floor() + 1.0, 1) } else { (x.floor(), 1 + k) }
                };
                let gy = (rect[1] + p.y).round();
                if gx >= W as f32 || gy >= H as f32 || gx + p.w as f32 + 2.0 <= 0.0 || gy + p.h as f32 <= 0.0 {
                    continue;
                }
                if self.seen.insert((key.px_bits, key.index, key.face, phase)) {
                    new += 1;
                }
            }
        }
        // Its own placements are not the canvas's: kept out of the
        // pass's "runs painted" and "through the shaper".
        let after = fulgurite_shell::text::text_counters();
        self.own.0 += after.shaped - before.shaped;
        self.own.1 += after.complex - before.complex;
        new
    }

    /// (distinct keys, distinct glyphs, phased keys) seen so far.
    fn counts(&self) -> (usize, usize, usize) {
        let glyphs: std::collections::HashSet<_> = self.seen.iter().map(|&(px, i, f, _)| (px, i, f)).collect();
        (self.seen.len(), glyphs.len(), self.seen.iter().filter(|k| k.3 != 0).count())
    }
}

fn main() {
    black_box(());
    let table = <Ui as Widget>::NODE_COUNT;
    let m = &mut *metrics();
    // **`GRID_LOOP=<n>`: `n` forced `mark_all` frames on one host and
    // nothing else**, for a counter (`perf stat -e instructions`) on the
    // arm alone — M63/T63.1, whose cost was found this way
    // (`docs/plan-style-capabilities.md` T63.1).
    if let Some(n) = std::env::var("GRID_LOOP").ok().and_then(|v| v.parse::<usize>().ok()) {
        let mut h = host(m);
        for i in 0..n {
            arm_forced(&mut h, i as i64 + 1, m);
        }
        black_box(&h);
        return;
    }

    // ---- T29.0: the fixture asserts its own shape ---------------------
    //
    // An arm that cannot exhibit the defect is a finding about the arm,
    // so these run before any number is taken from it. **Every bound
    // prints its measured quantity beside it**, because a bound that
    // cannot be exceeded reads exactly like one that holds.
    assert!(table >= 2000, "the frozen grid is {table} nodes, too few to show a whole-tree walk");
    let formula_at = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "formula")
        .expect("#formula must be a TABLE node — in an arena it would never go through #[bind]");
    let mut h = host(m);
    assert_eq!(h.app.ui.top.formula.as_str(), "= 0", "setup: the binding wrote the formula bar");

    // A single edit changes exactly one bound value.
    let status_before = h.app.ui.top.status.as_str().to_owned();
    h.app.cell = 41;
    h.pump_with(m);
    assert_eq!(h.app.ui.top.formula.as_str(), "= 41", "the edit reached the bound label");
    assert_eq!(h.app.ui.top.status.as_str(), status_before, "the edit touched a second label");

    // **The body must actually virtualize.** §2.1 requires a virtualized
    // body; the first version of this fixture satisfied that by
    // *declaration* — `Repeat::new(5000, ..)` — while the sheet ate the
    // whole column and left it a 1400x0 box, so it materialized one row.
    // `ROWS` is a constructor argument; these two are behaviour.
    let (win, vp) = (h.app.ui.body.window_len(), h.app.ui.body.viewport());
    assert!(win > 1, "the body materialized {win} row(s) — it is not virtualizing anything");
    assert!(vp > 0.0, "the body's viewport is {vp} px — nothing below the fold exists");

    // **What the frame actually contains.** 2,226 nodes exist; the
    // number that matters for a layout walk is how many have a box, and
    // for a paint cull how many are off the surface. Printed, not
    // asserted into a shape — a later reader needs to scale the headline.
    let laid_out = h.states.iter().filter(|s| s.size.w > 0.0 && s.size.h > 0.0).count();
    let off_surface = h.states.iter().filter(|s| s.pos.y >= H as f32 || s.pos.x >= W as f32).count();

    println!(
        "grid: {table} table nodes, {laid_out} with a non-degenerate box, \
         {off_surface} off-surface\n      \
         body: {win} of {ROWS} rows materialized, viewport {vp:.0} px, \
         #formula at table index {formula_at}\n"
    );

    // ---- M50/T50.2: the glyph cache holds a real screen ---------------
    //
    // The timed runs below rasterise on `Canvas::new`, block glyphs, so
    // their raster column is comparable with every table already
    // published. This draws the same grid on a truetype canvas instead —
    // three full frames, then twenty edits over their damage — and prints
    // the canvas's glyph cache. `uncached` is the risk
    // `docs/plan-raster-allocation.md` §5 names: a cap too small for a real
    // screen would keep the allocation gate green while a window
    // allocated. It must read 0, and so must the misses after warm-up.
    //
    // **`--shaping basic|complex`** (M81/T81.3): the truetype canvas's
    // stack in that mode; `complex` needs the benches `shaping` feature.
    // Since K81a's response (`docs/plan-shaped-paint.md`, "What building
    // found") a run with nothing to shape takes fontdue's path under
    // `Complex`, so this grid's Latin and digits reach no shaper and no
    // subpixel phase there.
    //
    // **K81b** (M81/T81.8) is `--shaping complex --content shaped`: a Hebrew
    // word before every cell and the bound value (`SHAPED_CONTENT`), so the
    // edited runs are shaped and land on thirds. Each edit prints its cache
    // misses beside the (glyph, phase) keys it introduces, counted by
    // `K81bKeys`, and the binary exits non-zero over 3× or on a reset.
    // Setup: shaper runs > 0 and keys > glyphs on the warm screen. `--content
    // latin` (the default) is the accept direction: 0 phased keys.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let shaping = match args.iter().position(|a| a == "--shaping").map(|i| args.get(i + 1).map(String::as_str)) {
        None | Some(Some("basic")) => fulgurite_shell::fonts::Shaping::Basic,
        #[cfg(feature = "shaping")]
        Some(Some("complex")) => fulgurite_shell::fonts::Shaping::Complex,
        Some(other) => panic!("--shaping takes basic or complex (complex needs the `shaping` feature), not {other:?}"),
    };
    // **`--content latin|shaped`** (M81/T81.8, K81b): see `SHAPED_CONTENT`.
    let shaped_content = match args.iter().position(|a| a == "--content").map(|i| args.get(i + 1).map(String::as_str)) {
        None | Some(Some("latin")) => false,
        Some(Some("shaped")) => true,
        Some(other) => panic!("--content takes latin or shaped, not {other:?}"),
    };
    if let Some(face) = FontStack::system() {
        let face = face.with_shaping(shaping);
        SHAPED_CONTENT.store(shaped_content, Ordering::Relaxed);
        // Measured by the stack that paints, so a shaped run's box is the
        // shaper's.
        let mut tm = FontMetrics::new(face.clone());
        let shaped0 = fulgurite_shell::text::text_counters();
        let mut hw = host(&mut tm);
        let mut tc = Canvas::with_font(W, H, &face);
        for _ in 0..3 {
            fulgurite::Renderer::render_scene(&mut tc, fulgurite::Scene::whole(&hw.list, W, H));
        }
        let _ = hw.take_damage_for_age(1);
        let warm = tc.glyph_cache_stats();
        // K81b's key counter: the distinct (glyph, phase) keys on the
        // surface, phased in **thirds by its own arithmetic**, not by
        // `pen_of`, so a renderer that quantised more finely than the
        // decision would show as misses over keys.
        let mut keys = K81bKeys::new(face.clone());
        keys.screen(&hw.list);
        let (warm_keys, warm_glyphs, warm_phased) = keys.counts();
        let mut per_edit = Vec::new();
        let mut over = Vec::new();
        for k in 0..20u32 {
            let before = tc.glyph_cache_stats().misses;
            arm_a(&mut hw, edit_value(k), &mut tm);
            for r in hw.take_damage_for_age(1).regions([0.0, 0.0, W as f32, H as f32]) {
                tc.clear_within(r, PAGE);
                tc.render_within(&hw.list, r);
            }
            let misses = tc.glyph_cache_stats().misses - before;
            let new = keys.screen(&hw.list);
            if misses > 3 * new {
                over.push(format!("edit {k}: {misses} misses over {new} new keys"));
            }
            per_edit.push((misses, new));
        }
        let after = tc.glyph_cache_stats();
        let shaped1 = fulgurite_shell::text::text_counters();
        let through = shaped1.complex - shaped0.complex - keys.own.1;
        SHAPED_CONTENT.store(false, Ordering::Relaxed);
        println!(
            "glyph cache [{shaping:?}, {} content]: warm {warm:?}; after 20 edits {after:?} (bound: uncached 0, resets 0, \
             misses after warm-up only for keys not yet drawn); {} runs painted, {through} shaper runs (measure and paint)",
            if shaped_content { "shaped" } else { "latin" },
            shaped1.shaped - shaped0.shaped - keys.own.0,
        );
        let (misses, new): (u64, u64) = per_edit.iter().fold((0, 0), |a, e| (a.0 + e.0, a.1 + e.1));
        println!(
            "K81b: warm screen {warm_keys} distinct (glyph, phase) keys over {warm_glyphs} distinct glyphs, {warm_phased} \
             phased; 20 edits: {misses} misses beside {new} new keys (bound per edit: misses <= 3 x new keys), per edit \
             (misses, new) {per_edit:?}; resets {} (bound 0)\n",
            after.resets
        );
        assert_eq!(after.uncached, 0, "the glyph cache drew {} glyphs uncached on the grid", after.uncached);
        assert_eq!(after.resets, 0, "the glyph cache reset {} times on one screen", after.resets);
        assert!(over.is_empty(), "K81b: phases thrash the glyph cache: {}", over.join("; "));
        if shaped_content && shaping != fulgurite_shell::fonts::Shaping::Basic {
            assert!(through > 0, "setup: no run of the shaped grid went through the shaper");
            assert!(
                warm_keys > warm_glyphs,
                "setup: {warm_keys} keys over {warm_glyphs} glyphs -- phases do not multiply the keys, so K81b counts nothing"
            );
        } else {
            // The accept direction: Latin (or a Basic stack) has no phase.
            assert_eq!(warm_phased, 0, "{warm_phased} phased keys on a grid with nothing to shape");
        }
    }

    // ---- the byte-identity gate --------------------------------------
    //
    // The arms must produce the *same frame*. Without this the probe
    // could report a saving that is really a frame which did less.
    // **A value whose formatted width differs from the one on screen.**
    // The first version compared at 7 against an initial "= 0" — the same
    // character count, so a stale box is the same size and the frames
    // agree however wrong the mark was. The injection that marks the
    // wrong subtree passed against it, which is how that was found.
    //
    // **And the control is in it** (M91, R-l-18). Until then this compared
    // `bound` with `narrowed` — two frames marked at #formula alone — and
    // printed the first as "mark_all". A `Boundaries` that skipped the
    // edited label's ancestors left both equally stale and the hashes
    // equal. `arm_forced` is the frame the saving is measured against, so
    // it is the one the narrowed frames must equal.
    let mut hf = host(m);
    let mut ha = host(m);
    let mut hb = host(m);
    let formula_w = |h: &Bounded| {
        h.states[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "formula")
            .expect("#formula must be on the table")]
        .size
        .w
    };
    let w0 = formula_w(&hf);
    arm_forced(&mut hf, 1_234_567, m);
    arm_a(&mut ha, 1_234_567, m);
    arm_b(&mut hb, 1_234_567, m);
    let (ff, fa, fb) = (hf.list.hash_from(0), ha.list.hash_from(0), hb.list.hash_from(0));
    let (wf, wa, wb) = (formula_w(&hf), formula_w(&ha), formula_w(&hb));
    println!(
        "frame hash: mark_all {ff:#x} (#formula {wf} px wide), bound {fa:#x} ({wa} px), narrowed {fb:#x} ({wb} px); \
         #formula was {w0} px before the edit"
    );
    assert!(wf != w0, "setup: the edit left #formula {w0} px wide, so a stale box is the right box");
    assert_eq!(ff, fa, "the bound arm does not draw the mark_all frame; the probe would be meaningless");
    assert_eq!(ff, fb, "the narrowed arm does not draw the mark_all frame; the probe would be meaningless");
    assert_eq!((wf, wf), (wa, wb), "#formula's box differs between the mark_all frame and a narrowed one");
    assert_eq!(hf.list.len(), ha.list.len(), "command counts differ (mark_all, bound)");
    assert_eq!(hf.list.len(), hb.list.len(), "command counts differ (mark_all, narrowed)");

    // ---- arm C's setup, asserted before it is measured ----------------
    //
    // AGENT.md's first vacuous shape is a click that never lands: the
    // frame is identical on both sides because nothing happened. So find
    // the button by hit test rather than by arithmetic on a layout, and
    // assert that the handler ran and that the host saw the event as
    // handled.
    let mut hc = host(m);
    let bump_at = {
        let s = hc.states[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "bump")
            .expect("#bump must be on the table")];
        (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
    };
    let hit = hc.probe(bump_at.0, bump_at.1).expect("nothing is under #bump's centre");
    let before = hc.app.cell;
    arm_c(&mut hc, bump_at, m);
    assert_eq!(hc.app.cell, before + 1, "the click did not reach on_bump — arm C measures nothing");
    assert_eq!(
        hc.app.ui.top.formula.as_str(),
        format!("= {}", before + 1),
        "the handler ran but the binding did not reach the label"
    );
    println!(
        "arm C: #bump at ({:.0},{:.0}), hit node {}, cell {before} -> {}",
        bump_at.0, bump_at.1, hit.node, hc.app.cell
    );

    // ---- M33/T33.4: the split twin draws the same frame ---------------
    //
    // A fresh host of each, ten clicks on #bump each: the split one's
    // handler writes `cell.value` and the binding renders it, so the
    // frames must agree byte for byte. Printed side by side.
    //
    // **Ten clicks, not one** (M91, R-l-18): the unsplit click is a
    // `mark_all` frame and the split click a narrowed one, and "= 1" is as
    // wide as the "= 0" on screen, so one click could not see a narrowed
    // frame that kept a stale box. "= 10" is wider, and that is asserted.
    {
        const CLICKS: i64 = 10;
        let mut u = host(m);
        let mut t = host_split(m);
        let split_w = |t: &BoundedSplit| {
            t.states[fulgurite::style::index_of_wid(<split::Ui as Widget>::SUB_TABLE, "formula")
                .expect("the split twin's #formula must be on the table")]
            .size
            .w
        };
        let w0 = split_w(&t);
        for _ in 0..CLICKS {
            arm_c(&mut u, bump_at, m);
            t.click(bump_at.0, bump_at.1);
            t.pump_with(m);
        }
        assert_eq!(u.app.cell, CLICKS, "the clicks did not all reach the unsplit grid's handler");
        assert_eq!(t.app.cell.value, CLICKS, "the clicks did not all reach the split twin's handler");
        let (hu, ht) = (u.list.hash_from(0), t.list.hash_from(0));
        let (wu, wt) = (formula_w(&u), split_w(&t));
        println!(
            "split twin: unsplit {hu:#x} (#formula {wu} px wide), split {ht:#x} ({wt} px, was {w0} px), formula {:?}",
            t.app.ui.top.formula.as_str()
        );
        assert!(wt != w0, "setup: {CLICKS} clicks left the split twin's #formula {w0} px wide");
        assert_eq!(hu, ht, "the split twin does not draw the unsplit grid's frame");
        assert_eq!(wu, wt, "the split twin's #formula box differs from the unsplit grid's");
    }

    // ---- T29.1: the probe --------------------------------------------
    const RUNS: usize = 8;
    const ITERS: usize = 40;
    println!(
        "\n{:<13} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>8} {:>8} {:>8} {:>7} {:>8} {:>9}",
        "arm", "input", "cascade", "layout", "place", "paint", "finish", "raster", "stage3", "pump", "frame",
        "gap", "outer", "damage px"
    );
    // Every run whose pump the stage sum does not account for, by more
    // than `GAP_BOUND` of the pump (M53/T53.0).
    let mut over: Vec<String> = Vec::new();

    for arm in ["mark_all", "bound", "narrowed", "handled"] {
        for run in 0..RUNS {
            let mut h = host(m);
            let r = measure(&mut h, ITERS, m, |h, m| {
                // `v` from a counter the closure owns: each frame must
                // write a value the label does not already hold.
                let v = (run * ITERS) as i64 + h.frame_number() as i64 + 1;
                match arm {
                    "mark_all" => arm_forced(h, v, m),
                    "bound" => arm_a(h, v, m),
                    "narrowed" => arm_b(h, v, m),
                    _ => arm_c(h, bump_at, m),
                }
            });
            r.print(arm);
            gap_check(&mut over, arm, run, &r);
        }
        println!();
    }

    // **M29/T29.6: the same click, on the split twin.** Its handler can
    // reach only `cell`, so the host marks the node the event consumed
    // and the binding marks the formula bar — and the frame should land
    // on the `narrowed` row, not the `mark_all` one.
    for run in 0..RUNS {
        let mut h = host_split(m);
        let r = measure(&mut h, ITERS, m, |h, m| {
            h.click(bump_at.0, bump_at.1);
            pump(h, m);
        });
        r.print("handled/split");
        gap_check(&mut over, "handled/split", run, &r);
    }
    println!();

    // **M92/T92.62 (c): a slider polled in `after_update`, against a
    // click that writes the same field through `#[bind]`** (R-g-api-3,
    // D14). The drag presses the knob once and moves one pixel a frame
    // under capture, so every frame changes the value; the setup asserts
    // that it did and that the formula bar shows it. The click row is the
    // narrowed frame on the same application.
    for (arm, drag) in [("slider/polled", true), ("button/bound", false)] {
        for run in 0..RUNS {
            let mut h = host_polled(m);
            let (kx, ky) = polled_centre(&h, "knob");
            let bump = polled_centre(&h, "bump");
            let mut x = kx;
            if drag {
                h.post(fulgurite::Event::down(kx, ky));
                pump(&mut h, m);
            }
            let (v0, c0) = (h.app.ui.top.knob.value(), h.app.cell.value);
            let r = measure(&mut h, ITERS, m, |h, m| {
                if drag {
                    x += 1.0;
                    h.post(fulgurite::Event::PointerMove { x, y: ky });
                    pump(h, m);
                } else {
                    h.click(bump.0, bump.1);
                    pump(h, m);
                }
            });
            if drag {
                assert!(h.app.ui.top.knob.value() > v0, "setup: the drag did not move the slider ({v0} -> {})", h.app.ui.top.knob.value());
                assert_eq!(h.app.cell.value, h.app.seen, "setup: the hook did not copy the slider into the state");
                // **Not a frame late since M92/T92.72** (R-g-close-64):
                // the hook runs after the bindings, and the bindings run
                // again when it wrote, so the bar shows the value the hook
                // copied this frame. Printed, once, beside an idle pump.
                let shown = h.app.ui.top.formula.as_str().to_owned();
                pump(&mut h, m);
                if run == 0 {
                    println!("slider/polled: after the last drag frame the bar read {shown:?} with the state at {}; one pump later {:?}", h.app.cell.value, h.app.ui.top.formula.as_str());
                }
            } else {
                assert_eq!(h.app.cell.value, c0 + ITERS as i64, "setup: the clicks did not all reach the handler");
            }
            assert_eq!(h.app.ui.top.formula.as_str(), format!("= {}", h.app.cell.value), "setup: the binding did not show the field");
            r.print(arm);
            gap_check(&mut over, arm, run, &r);
        }
        println!();
    }

    // **M92/T92.72 (R-g-api-3): the same drag through `on_change`.** The
    // knob's handler writes the field the bar binds, so the frame is the
    // narrowed one and the bar shows the value the frame it moved.
    for run in 0..RUNS {
        let mut h = host_wired(m);
        let at = |h: &BoundedWired, wid: &str| {
            let s = h.states[fulgurite::style::index_of_wid(<wired::Ui as Widget>::SUB_TABLE, wid).expect("the wired twin's id")];
            (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
        };
        let (kx, ky) = at(&h, "knob");
        let mut x = kx;
        h.post(fulgurite::Event::down(kx, ky));
        pump(&mut h, m);
        let v0 = h.app.ui.top.knob.value();
        let r = measure(&mut h, ITERS, m, |h, m| {
            x += 1.0;
            h.post(fulgurite::Event::PointerMove { x, y: ky });
            pump(h, m);
        });
        assert!(h.app.ui.top.knob.value() > v0, "setup: the drag did not move the slider");
        assert_eq!(h.app.cell.value, (h.app.ui.top.knob.value() * 1000.0) as i64, "setup: on_change did not write the state");
        assert_eq!(h.app.ui.top.formula.as_str(), format!("= {}", h.app.cell.value), "the bar did not show the value the frame it moved");
        r.print("slider/on_change");
        gap_check(&mut over, "slider/on_change", run, &r);
    }
    println!();

    // **M92/T92.60 (R-g-close-31): a scroll.** T92.90's kill named a scroll
    // row of this bench, and there was none. One wheel notch of one row
    // over the body each frame: the repeater consumes it, re-deals its
    // window and binds the rows that came into view, which is the frame a
    // scrolled spreadsheet produces. Unsplit, a consumed event marks the
    // whole tree (R-g-frame-4); split, only the repeater. The setup is
    // asserted: forty notches must move the window forty rows.
    for (arm, split) in [("scroll", false), ("scroll/split", true)] {
        for run in 0..RUNS {
            let r = if split {
                let mut h = host_split(m);
                let at = body_centre(&h.states, <split::Ui as Widget>::SUB_TABLE);
                let first = h.app.ui.body.first_row();
                let r = measure(&mut h, ITERS, m, |h, m| arm_s(h, at, m));
                assert_eq!(h.app.ui.body.first_row(), first + ITERS, "setup: the scroll did not move the split body");
                r
            } else {
                let mut h = host(m);
                let at = body_centre(&h.states, <Ui as Widget>::SUB_TABLE);
                let first = h.app.ui.body.first_row();
                let r = measure(&mut h, ITERS, m, |h, m| arm_s(h, at, m));
                assert_eq!(h.app.ui.body.first_row(), first + ITERS, "setup: the scroll did not move the body");
                r
            };
            r.print(arm);
            gap_check(&mut over, arm, run, &r);
        }
        println!();
    }

    println!(
        "   `layout` is the only stage a narrower mark can help. `place` takes no\n   \
         `Changed` and walks every node, so it is a floor neither arm can move;\n   \
         `paint` walks the whole table either way (T16.8 refused a paint skip);\n   \
         `raster` is damage-bounded, so every arm rasterises the same few pixels.\n\n   \
         `handled` is the frame a real click produces. It should land on the\n   \
         `mark_all` row however the binding is narrowed, because a consumed event\n   \
         calls mark_all() before App::update is asked anything — which is what\n   \
         decides how much of this milestone is reachable at all.\n\n   \
         damage px is the value's digit count, not run-to-run variation: a wider\n   \
         `#formula` shifts `#status` beside it, so a frame that adds a digit\n   \
         damages the toolbar row. The first edit after a fresh host damages the\n   \
         whole surface; the per-run median excludes it."
    );

    // ---- M53/T53.0/T53.1: the stage sum against the pump --------------
    println!(
        "\n   Every column but `raster`, `outer` and `damage px` is the host's own\n   \
         `stage_timings` (M53/T53.1). `pump` is all of `pump_with`; `frame` is\n   \
         pump + raster, the figure to cite; `stage3` is layout + place + paint +\n   \
         raster, which this table published as the frame until T53.1. `gap` is\n   \
         pump minus the six stages, bounded at {:.0}% of the pump per run; `outer`\n   \
         is the same pump timed from outside the call, as a check on the host's.",
        GAP_BOUND * 100.0
    );
    if !over.is_empty() {
        println!("\n!! {} of the runs above: the stage sum does not account for the pump", over.len());
        for o in &over {
            println!("   {o}");
        }
        std::process::exit(1);
    }
}

/// One run's stage sum against its pump, and a failure if the gap is
/// over [`GAP_BOUND`] of the pump — the quantity beside its bound.
fn gap_check(over: &mut Vec<String>, arm: &str, run: usize, r: &Run) {
    let bound = GAP_BOUND * r.pump;
    let line = format!(
        "{arm} run {run}: stage-sum {:.2} vs pump {:.2}, gap {:.2} µs (bound {bound:.2})",
        r.pump - r.gap,
        r.pump,
        r.gap
    );
    if r.gap.abs() > bound {
        over.push(line);
    }
}
