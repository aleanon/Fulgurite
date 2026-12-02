//! M25/T25.2: every kind's declared [`Seed::reads`] against what its
//! output actually does.
//!
//! The sheet lint reports a rule that sets a field no matched node
//! reads. That is only as true as the masks, and a mask written by hand
//! is a claim — so this measures one. For each kind, for each `Style`
//! field, it renders the kind twice under a stylesheet that differs
//! **only in that field**, in four pointer states, and records whether
//! the display list or any node's geometry changed. The declared mask
//! must equal the measured set in both directions:
//!
//! - a field declared and not measured is a mask that lies, and the lint
//!   would stay silent on a rule that does nothing;
//! - a field measured and not declared is a lint that fires on a rule
//!   that works.
//!
//! `cursor` changes no frame — the host reads it off the hovered node
//! (`Host::cursor`) — so it counts as read exactly when a hit at the
//! kind's centre lands on the kind itself.
//!
//! `transition` changes no frame either (M86/T86.1): the host reads it
//! when a pointer bit flips and moves the shade `hover_dim` and
//! `pressed_dim` give, through `NodeState::paint_mix`. So it counts as
//! read exactly when either dim was measured as read — a kind with no
//! shade has nothing to move.
//!
//! `align_self` is read by the parent the same way (M64/T64.10), and
//! measured the same way (`honours_align_self`).
//!
//! `margin` is read by the layout *around* a node (M63/T63.2), so on a
//! seed `Fields::MARGIN` means "honours its children's margins", and it is
//! measured that way: a kind reads it exactly when a margin on its first
//! table child moves anything (`honours_margin`). A kind with no table
//! child reads it never. **Only meaningful with the core's opt-in `margin`
//! feature**, which `dev-shape` turns on for this binary: without it no kind
//! honours a margin and none declares one, so the two agree trivially.
//!
//! **Why every render sets a base background, colour and size.** A
//! transparent background hides `radius`, `shadow` and both dims; a
//! shrink-wrapped container hides `align`. The base makes each field
//! able to show, and the setup assertion below checks the probe rule
//! landed at all, asserted on the cascade's answer rather than on the
//! frame, because not every kind honours `visible` (an `Either`'s own
//! node does not). A kind that declares it is held to hiding its whole
//! subtree, not only its own slot (`hides_its_subtree`, M91/R-macros-2).

use fulgurite::display::DisplayList;
use fulgurite_widgets::ops::{Button, Fixed, Label, Spacer};
use fulgurite::repeat::Repeat;
use fulgurite_widgets::select::Select;
use fulgurite::style::{Cursor, Fields, Seed, Stylesheet, TextOverflow};
use fulgurite::{pass, Align, Color, Constraints, Dyn, Edges, Either, ImageId, Length, List, Node, NodeState, Patch, Point, Rule, Selector, Size, StaticTree, Widget};
use fulgurite_widgets::{CheckBox, Glass, Image, Popup, Radio, ScrollView, Slider, Switch, TextArea, TextInput};
use fulgurite_widgets::{
    Combobox, Drawer, Labelled, Menu, Modal, Pad, PickList, Picker, SearchInput, SeekTrack, Sheet, VSplitPane, COLOR,
    DATE, FILE, TIME,
};
use fulgurite_widgets::prelude::*;

// The capacities are the application's (M92/T92.92): this file's own.
type BarChart = fulgurite_widgets::BarChart<4>;
type LineChart = fulgurite_widgets::LineChart<4>;
type PieChart = fulgurite_widgets::PieChart<4>;

const LIMITS: Constraints = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 300.0 };

#[derive(Clone, Copy, Debug)]
enum Scenario {
    Plain,
    Hovered,
    Pressed,
    Focused,
}

const SCENARIOS: [Scenario; 4] =
    [Scenario::Plain, Scenario::Hovered, Scenario::Pressed, Scenario::Focused];

/// A base every render shares, so each field has something to act on.
const BASE: Patch = Patch::new()
    .background(Color(90, 90, 90, 255))
    .color(Color(30, 30, 30, 255))
    .width(Length::Fixed(200.0))
    .height(Length::Fixed(60.0));

/// The same base at the node's own size.
///
/// **Needed because a fixed size hides every field that only changes
/// intrinsic size.** Measured under `BASE` alone, `Button` read no
/// `padding`: its layout adds padding to the text's measured box, and a
/// fixed 200×60 swallows the difference, while its paint centres the
/// text in the box and never looks at the inset. A `button` padding rule
/// plainly works, so a mask declared from that measurement would have
/// made the lint fire on it. Each field is measured under both bases.
const BASE_SHRINK: Patch =
    Patch::new().background(Color(90, 90, 90, 255)).color(Color(30, 30, 30, 255));

/// A value for `name` that differs from every kind's default and from
/// `BASE`.
fn patch_for(name: &str) -> Patch {
    let p = Patch::new();
    match name {
        "width" => p.width(Length::Fixed(173.0)),
        "height" => p.height(Length::Fixed(71.0)),
        "padding" => p.padding(Edges::all(9.5)),
        "spacing" => p.spacing(13.0),
        "align" => p.align(Align::Center),
        "cursor" => p.cursor(Cursor::Grab),
        "focus_ring" => p.focus_ring(5),
        "visible" => p.visible(false),
        "color" => p.color(Color(11, 200, 33, 255)),
        "background" => p.background(Color(200, 40, 90, 255)),
        "radius" => p.radius(7.5),
        "font_size" => p.font_size(23.0),
        "font_weight" => p.font_weight(800.0),
        // 7, not 6: 6 is `AppBar`'s own default, so the probe could not
        // move it (M80/T80.3, the first time a bar was measured).
        "shadow" => p.shadow(7.0),
        "pressed_dim" => p.pressed_dim(0.5),
        "hover_dim" => p.hover_dim(0.5),
        // One probe for the pair: a width with no colour draws
        // nothing and a colour with no width is invisible, which is
        // why `Fields::BORDER` is one bit (M27/T27.11).
        "border" => p.border_width(3).border_color(Color(250, 10, 10, 255)),
        // M80/T80.2: 1.5x changes even a single line's height (CSS's
        // rule, "a single line included"), and the paint byte either way.
        "line_height" => p.line_height(1.5),
        // M80/T80.3: differs from `Label`'s default (`Wrap`) and from
        // `AppBar`'s (`Ellipsis`), so it moves both: a label that wrapped
        // becomes one line, and a bar's cut title loses its mark.
        "overflow" => p.overflow(TextOverflow::Clip),
        // M82/T82.3: entry 0 of `PROBE_FILLS`, which every render's list
        // carries, so a kind that calls `ops::fill` paints one more
        // command whatever its background.
        "background_fill" => p.background_fill(1),
        // M63/T63.3: `Center`, so the run's command differs from the
        // default `Start` whether or not the ink has room to move.
        "text_align" => p.text_align(fulgurite::style::TextAlign::Center),
        // M63/T63.4: half, so every colour the kind's subtree paints moves.
        // Applied by the probe's parent (`ops::paint_child`), and declared
        // for every kind by `Seed::new`: a kind that resolves no paint state
        // of its own says so with `Seed::unfaded`.
        "opacity" => p.opacity(0.5),
        // M64/T64.9: `Center` moves the children of a row with free space
        // (`BASE`'s 200 px); 15 px moves a flow's second line.
        "justify" => p.justify(fulgurite::style::Justify::Center),
        "line_gap" => p.line_gap(15.0),
        // M64/T64.11: a derived container's paint pushes a clip around its
        // children, which changes the list whether or not anything escapes.
        "box_overflow" => p.box_overflow(fulgurite::style::Overflow::Clip),
        // M64/T64.12: the run's look byte, which a `Label` hands its
        // painter, so the command differs whether or not a face draws it.
        "text_decoration" => p.text_decoration(fulgurite::style::TextDecoration::Underline),
        other => panic!("no probe value for field {other}"),
    }
}

type Frame = (u64, usize, Vec<(Size, Point)>, bool);

/// The fill table every render's list carries — M82/T82.3. Without one,
/// `ops::fill` finds no entry and a `background_fill` probe could move
/// nothing, so every kind would measure as not reading the bit.
const PROBE_FILLS: [fulgurite::style::Fill; 1] = [fulgurite::style::Fill::new(
    fulgurite::display::Stops {
        at: [0, 255, 0, 0],
        color: [Color(250, 0, 0, 255), Color(0, 0, 250, 255), Color(0, 0, 0, 0), Color(0, 0, 0, 0)],
        len: 2,
    },
    fulgurite::display::GradShape::Linear { angle: 0.0 },
)];

fn probe_index<R: Widget>() -> usize {
    fulgurite::style::index_of_wid(R::SUB_TABLE, "probe").expect("the probe root carries #probe")
}

fn render<R: Widget + Node + Default>(setup: fn(&mut R), sheet: &[Rule], sc: Scenario) -> Frame {
    let mut root = R::default();
    setup(&mut root);
    let mut styles = pass::default_styles(&root);
    fulgurite::style::cascade_deep(&mut root, Stylesheet::new(sheet), &mut styles);
    let i = probe_index::<R>();
    let mut st = vec![NodeState::default(); R::NODE_COUNT];
    match sc {
        Scenario::Plain => {}
        Scenario::Hovered => st[i].hovered = true,
        Scenario::Pressed => {
            st[i].hovered = true;
            st[i].pressed = true;
        }
        Scenario::Focused => st[i].focused = true,
    }
    pass::layout(&mut root, &styles, &mut st, LIMITS);
    let mut list = DisplayList::new();
    list.set_fills(&PROBE_FILLS);
    pass::paint(&root, &st, &mut list);
    // **The host's ring, as the host draws it** — M57/A6. No widget draws
    // its own ring any more; the host does, once, around the keyboard-
    // focused node, reading that node's `focus_ring` and `radius`. So a
    // focused kind's output is its paint *plus* that ring, or every
    // focusable kind would measure as not reading `focus_ring`.
    if matches!(sc, Scenario::Focused) {
        fulgurite::ops::focus_ring(&st[i], Color(0, 0, 255, 255), &mut list);
    }
    let geometry = st.iter().map(|s| (s.size, s.pos)).collect();
    let hits_itself = lands_on_itself(&root, &st, i);
    (list.hash_from(0), list.len(), geometry, hits_itself)
}

/// **Whether a hit anywhere on node `i` lands on `i` itself**, sampled on
/// a 9×9 grid of points inside its box — M94/T94.12. The centre alone
/// (which this was) misses a part of the box the node claims for itself:
/// a `SearchField` hands every hit to its field but keeps its ×, at the
/// right edge, so the host shows its own `cursor` there, and the centre
/// measured it as unread.
fn lands_on_itself<R: Node>(root: &R, st: &[NodeState], i: usize) -> bool {
    let c = st[i];
    (0..9).any(|a| {
        (0..9).any(|b| {
            let x = c.pos.x + c.size.w * (a as f32 + 0.5) / 9.0;
            let y = c.pos.y + c.size.h * (b as f32 + 0.5) / 9.0;
            pass::hit_test(root, st, x, y).is_some_and(|h| h.node as usize == i)
        })
    })
}

/// The fields `R`'s probed node is measured to read, in one instance
/// state.
///
/// **Only the pointer states the node can actually be in.** The first
/// version set `hovered` and `pressed` on every kind, so a badge — which
/// no hit ever lands on — measured as reading `hover_dim`, and a rule
/// giving it one would have gone unreported while doing nothing on
/// screen. Hovered and pressed are probed only where a hit lands on the
/// node itself; focused only where the table marks it focusable.
fn measured<R: Widget + Node + Default>(setup: fn(&mut R)) -> Fields {
    let i = probe_index::<R>();
    let focusable = R::SUB_TABLE[i].is_focusable();
    let mut read = Fields::NONE;
    for base_patch in [BASE, BASE_SHRINK] {
        let base = Rule::new(Selector::Id("probe"), base_patch);
        let hittable = render(setup, &[base], Scenario::Plain).3;
        for (field, name) in Fields::EACH {
            if name == "cursor" {
                if hittable {
                    read = read.union(field);
                }
                continue;
            }
            if name == "transition" || name == "margin" || name == "align_self" {
                continue;
            }
            let with = [base, Rule::new(Selector::Id("probe"), patch_for(name))];
            for sc in SCENARIOS {
                let reachable = match sc {
                    Scenario::Plain => true,
                    Scenario::Hovered | Scenario::Pressed => hittable,
                    Scenario::Focused => focusable,
                };
                if !reachable {
                    continue;
                }
                let (a, b) = (render(setup, &[base], sc), render(setup, &with, sc));
                if (a.0, a.1, &a.2) != (b.0, b.1, &b.2) {
                    read = read.union(field);
                    break;
                }
            }
        }
    }
    if read.contains(Fields::HOVER_DIM) || read.contains(Fields::PRESSED_DIM) {
        read = read.union(Fields::TRANSITION);
    }
    read
}

/// Measured over every instance state a kind is given — a toggle paints
/// `background` only when it is off, so probing it on alone under-reads.
fn check<R: Widget + Node + Default>(setups: &[fn(&mut R)]) -> (&'static str, Fields, Fields) {
    let mut read = Fields::NONE;
    for setup in setups {
        read = read.union(check_one::<R>(*setup));
    }
    let seed: Seed = R::SEEDS[probe_index::<R>()];
    (seed.kind, seed.reads, read)
}

fn check_one<R: Widget + Node + Default>(setup: fn(&mut R)) -> Fields {
    // Setup: the probe rule reaches the node's style row. Asserted on the
    // *cascade's* answer, not on the frame — a kind may legitimately read
    // nothing (an `Either` forwards to its showing child), and a setup
    // check that assumed every kind reads `visible` fired on exactly the
    // kind this lint exists to find.
    let mut root = R::default();
    setup(&mut root);
    let mut styles = pass::default_styles(&root);
    let rule = Rule::new(Selector::Id("probe"), BASE.visible(false));
    fulgurite::style::cascade_deep(&mut root, Stylesheet::new(&[rule]), &mut styles);
    let i = probe_index::<R>();
    assert!(
        !styles[i].visible && styles[i].width == Length::Fixed(200.0),
        "{}: the probe rule did not reach the node's style row",
        R::SEEDS[i].kind
    );
    if R::SEEDS[i].reads.contains(Fields::VISIBLE) {
        hides_its_subtree::<R>(setup);
    }
    let mut read = measured(setup);
    if honours_margin::<R>(setup) {
        read = read.union(Fields::MARGIN);
    }
    if honours_align_self::<R>(setup) {
        read = read.union(Fields::ALIGN_SELF);
    }
    read
}

/// **Whether the probed kind honours its children's `align-self`** —
/// M64/T64.10, measured as [`honours_margin`] measures a margin: whether
/// `end`, then `fill`, on its first table child's style row moves anything,
/// under either base.
fn honours_align_self<R: Widget + Node + Default>(setup: fn(&mut R)) -> bool {
    let i = probe_index::<R>();
    let d = R::SUB_TABLE[i];
    if d.child_count == 0 {
        return false;
    }
    let child = d.first_child as usize;
    let frame = |base: Patch, with: Option<Align>| {
        let mut root = R::default();
        setup(&mut root);
        let mut styles = pass::default_styles(&root);
        let sheet = [Rule::new(Selector::Id("probe"), base)];
        fulgurite::style::cascade_deep(&mut root, Stylesheet::new(&sheet), &mut styles);
        if with.is_some() {
            styles[child].arrange = styles[child].arrange.with_align_self(with);
        }
        let mut st = vec![NodeState::default(); R::NODE_COUNT];
        pass::layout(&mut root, &styles, &mut st, LIMITS);
        let mut list = DisplayList::new();
        list.set_fills(&PROBE_FILLS);
        pass::paint(&root, &st, &mut list);
        let geometry: Vec<(Size, Point)> = st.iter().map(|s| (s.size, s.pos)).collect();
        (list.hash_from(0), list.len(), geometry)
    };
    [BASE, BASE_SHRINK].into_iter().any(|base| {
        [Align::End, Align::Fill].into_iter().any(|a| frame(base, None) != frame(base, Some(a)))
    })
}

/// **Whether the probed kind honours its children's margins** — M63/T63.2:
/// whether a margin on its first table child changes the frame or any
/// node's geometry, under either base. The margin is written into the
/// child's style row after the cascade, because no selector reaches that
/// child alone (the probe root's `tail` is a label too).
fn honours_margin<R: Widget + Node + Default>(setup: fn(&mut R)) -> bool {
    let i = probe_index::<R>();
    let d = R::SUB_TABLE[i];
    if d.child_count == 0 {
        return false;
    }
    let child = d.first_child as usize;
    let margin = fulgurite::style::Margin::NONE.with(
        Patch::LEFT | Patch::RIGHT | Patch::TOP | Patch::BOTTOM,
        Edges { left: 5.0, right: 6.0, top: 7.0, bottom: 8.0 },
    );
    let frame = |base: Patch, with: bool| {
        let mut root = R::default();
        setup(&mut root);
        let mut styles = pass::default_styles(&root);
        let sheet = [Rule::new(Selector::Id("probe"), base)];
        fulgurite::style::cascade_deep(&mut root, Stylesheet::new(&sheet), &mut styles);
        if with {
            styles[child].margin = margin;
        }
        let mut st = vec![NodeState::default(); R::NODE_COUNT];
        pass::layout(&mut root, &styles, &mut st, LIMITS);
        let mut list = DisplayList::new();
        list.set_fills(&PROBE_FILLS);
        pass::paint(&root, &st, &mut list);
        let geometry: Vec<(Size, Point)> = st.iter().map(|s| (s.size, s.pos)).collect();
        (list.hash_from(0), list.len(), geometry)
    };
    [BASE, BASE_SHRINK].into_iter().any(|base| frame(base, false) != frame(base, true))
}

/// **A kind that declares `visible` hides its whole subtree** — M91,
/// R-macros-2.
///
/// `measured` counts a field as read when the frame or any node's
/// geometry changes, and a kind that zeroes only its own slot changes
/// its own geometry: the derived enum did exactly that, measured as
/// reading `visible`, and went on laying out and painting its active
/// variant (R-macros-1). So for the one field whose promise is about the
/// subtree, the subtree is asserted: every node under the probe is 0x0,
/// and nothing is inked. The rest of the probe's tree is a transparent
/// column and an empty label, so any inked area is the probe's.
fn hides_its_subtree<R: Widget + Node + Default>(setup: fn(&mut R)) {
    let mut root = R::default();
    setup(&mut root);
    let mut styles = pass::default_styles(&root);
    let rule = Rule::new(Selector::Id("probe"), BASE.visible(false));
    fulgurite::style::cascade_deep(&mut root, Stylesheet::new(&[rule]), &mut styles);
    let i = probe_index::<R>();
    let mut st = vec![NodeState::default(); R::NODE_COUNT];
    pass::layout(&mut root, &styles, &mut st, LIMITS);
    let mut list = DisplayList::new();
    list.set_fills(&PROBE_FILLS);
    pass::paint(&root, &st, &mut list);
    let kind = R::SEEDS[i].kind;
    let range = fulgurite::style::subtree_range(R::SUB_TABLE, i);
    let sized: Vec<usize> =
        range.clone().filter(|&k| st[k].size.w > 0.0 || st[k].size.h > 0.0).collect();
    let inked = inked_area(&list);
    assert!(
        sized.is_empty() && inked == 0.0,
        "{kind}: `visible: false` did not hide its subtree: \
         nodes {sized:?} of {range:?} keep a size, {inked} px² inked (bound 0)"
    );
}

/// Every command's covered area inside the clip in force when it was
/// recorded, a line's as its length times its width. Clipped, because an
/// arena owner (`List`, `Dyn`) paints its rows under its own clip, and a
/// hidden one's clip is empty: its rows are recorded and draw nothing.
fn inked_area(list: &DisplayList) -> f32 {
    use fulgurite::Cmd;
    let mut clips: Vec<[f32; 4]> = vec![[f32::MIN, f32::MIN, f32::MAX, f32::MAX]];
    let mut total = 0.0;
    for c in &list.cmds {
        let clip = *clips.last().expect("the window's own clip is never popped");
        let area = |r: [f32; 4]| {
            let (x0, y0) = (r[0].max(clip[0]), r[1].max(clip[1]));
            let (x1, y1) = (r[2].min(clip[2]), r[3].min(clip[3]));
            (x1 - x0).max(0.0) * (y1 - y0).max(0.0)
        };
        // The clip scopes first and apart: in the match below, a `_` arm
        // is unreachable without the core's `shader` feature (every
        // variant named) and required with it, which clippy's `-D
        // warnings` refuses one way or the other.
        if let Cmd::PushClip { rect } = c {
            clips.push([rect[0].max(clip[0]), rect[1].max(clip[1]), rect[2].min(clip[2]), rect[3].min(clip[3])]);
            continue;
        }
        if let Cmd::PopClip = c {
            clips.pop();
            continue;
        }
        total += match c {
            Cmd::Rect { rect, .. }
            | Cmd::Text { rect, .. }
            | Cmd::RoundedRect { rect, .. }
            | Cmd::StrokedRect { rect, .. }
            | Cmd::Shadow { rect, .. }
            | Cmd::Gradient { rect, .. }
            | Cmd::Image { rect, .. }
            | Cmd::Glass { rect, .. }
            | Cmd::Path { rect, .. } => area(*rect),
            Cmd::Line { a, b, width, .. } => area([
                a.x.min(b.x) - width / 2.0,
                a.y.min(b.y) - width / 2.0,
                a.x.max(b.x) + width / 2.0,
                a.y.max(b.y) + width / 2.0,
            ]),
            _ => 0.0,
        };
    }
    total
}

/// A derived enum, whose kind is its own ident like a struct's.
#[derive(StaticTree)]
enum Stage {
    Words(Label<String>),
    Block(Fixed),
}

impl Default for Stage {
    fn default() -> Self {
        Stage::Words(label("stage"))
    }
}

/// A two-child derived container, so `spacing` and `align` can show.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0)]
struct Pair {
    a: Label<String>,
    b: Label<String>,
}

/// The other three derived modes (M91, R-macros-6): one seed mask was
/// emitted for every container, and nothing here measured a stack, a
/// wrap or a grid, so a stack declared `spacing` it never reads.
#[derive(StaticTree, Default)]
#[widget(stack)]
struct Layers {
    a: Label<String>,
    b: Label<String>,
}

#[derive(StaticTree, Default)]
#[widget(wrap, spacing = 2.0)]
struct Flowed {
    a: Label<String>,
    b: Label<String>,
}

#[derive(StaticTree, Default)]
#[widget(grid, columns = 2, spacing = 2.0)]
struct Celled {
    a: Label<String>,
    b: Label<String>,
    c: Label<String>,
}

fn label(text: &str) -> Label<String> {
    let mut l = Label::<String>::default();
    l.set(text.to_owned());
    l
}

fn bind_label(l: &mut Label<String>, row: usize, _: &()) {
    l.set(format!("row {row}"));
}

fn bind_row(b: &mut fulgurite_widgets::select::Row<()>, row: usize, _: &()) {
    b.label = format!("option {row}");
}

macro_rules! kinds {
    ($( $(#[$m:meta])* $root:ident : $ty:ty = [ $($setup:expr),+ $(,)? ] ;)*) => {
        $(
            $(#[$m])*
            #[derive(StaticTree, Default)]
            #[widget(column, spacing = 3.0)]
            struct $root {
                #[widget_id("probe")]
                w: $ty,
                tail: Label,
            }
        )*

        /// Every kind in both crates, measured: `table_kinds` and
        /// [`the_table_names_every_kind_the_framework_ships`] hold that
        /// claim to the source (M94/T94.12).
        // Pushed one row at a time, so a row can carry a `cfg`.
        #[allow(clippy::vec_init_then_push)]
        fn all_kinds() -> Vec<(&'static str, Fields, Fields)> {
            let mut rows = Vec::new();
            $( $(#[$m])* rows.push(check::<$root>(&[$($setup),+])); )*
            rows
        }

        /// The kind each row probes, without measuring it.
        // Pushed one row at a time, so a row can carry a `cfg`.
        #[allow(clippy::vec_init_then_push)]
        fn table_kinds() -> Vec<&'static str> {
            let mut kinds = Vec::new();
            $( $(#[$m])* kinds.push(<$ty as Widget>::KIND); )*
            kinds
        }

        /// Every kind's size limits, measured (M63/T63.1): the kinds that
        /// declare a width or a height and do not honour its limit.
        fn all_limits() -> (usize, Vec<String>) {
            let mut wrong = Vec::new();
            let mut probed = 0;
            $( $(#[$m])* { probed += limits_honoured::<$root>(&[$($setup),+], &mut wrong); } )*
            (probed, wrong)
        }
    };
}

kinds! {
    // M80/T80.3: long enough to wrap at `BASE`'s 200 px (and at the
    // shrink base's 400), or `overflow` has nothing to cut and measures as
    // unread. `wrapping_label_probes_wrap` asserts that setup.
    PLabel: Label<String> = [|r| { r.w.set(LONG.to_owned()); }];
    PFixed: Fixed = [|r| { r.w.w = 20.0; r.w.h = 10.0; }];
    PSpacer: Spacer = [|_| {}];
    PButton: Button<(), String> = [|r| r.w.label = "go".to_owned()];
    PCheck: CheckBox<()> = [|r| r.w.on = true, |r| r.w.on = false];
    PRadio: Radio<()> = [|r| r.w.on = true, |r| r.w.on = false];
    PSwitch: Switch<()> = [|r| r.w.on = true, |r| r.w.on = false];
    PSlider: Slider = [|r| r.w = Slider::new(0.5)];
    PInput: TextInput = [|r| r.w = TextInput::new("abc"), |r| r.w = TextInput::new("")];
    PArea: TextArea = [|r| r.w = TextArea::new("ab\ncd"), |r| r.w = TextArea::new("")];
    PScroll: ScrollView<Label<String>> = [|r| { r.w.content.set("scrolled".to_owned()); }];
    PSelect: Select<(), ()> = [
        |r| { r.w = Select::new(3, 20.0, bind_row); r.w.open(); },
        |r| r.w = Select::new(3, 20.0, bind_row),
    ];
    PRepeat: Repeat<Label<String>, ()> = [|r| r.w = Repeat::new(3, 20.0, bind_label)];
    PImage: Image = [|r| r.w = Image::new(ImageId(1), Size { w: 40.0, h: 30.0 })];
    PGlass: Glass<Label<String>> = [|r| { r.w.content.set("glass".to_owned()); }];
    PPopup: Popup<Label<String>> = [
        |r| { r.w.open = true; r.w.content.set("pop".to_owned()); },
        |r| { r.w.content.set("pop".to_owned()); },
    ];
    PEither: Either<Label<String>, Fixed> = [|r| { r.w.a.set("a".to_owned()); }];
    PList: List<Label<String>> = [|r| r.w = List::new(vec![label("one"), label("two")])];
    PDyn: Dyn<()> = [|r| r.w = Dyn::new(label("dyn"))];
    PPair: Pair = [|r| { r.w.a.set("a".to_owned()); r.w.b.set("b".to_owned()); }];
    PStage: Stage = [|_| {}, |r| r.w = Stage::Block(Fixed { w: 20.0, h: 10.0 })];
    PLayers: Layers = [|r| { r.w.a.set("a".to_owned()); r.w.b.set("bb".to_owned()); }];
    // M64/T64.9: the second setup breaks a line (each label wraps at the
    // flow's width), or the line gap has no second line to move.
    PFlowed: Flowed = [
        |r| { r.w.a.set("a".to_owned()); r.w.b.set("b".to_owned()); },
        |r| { r.w.a.set(LONG.to_owned()); r.w.b.set(LONG.to_owned()); },
    ];
    PCelled: Celled = [|r| { r.w.a.set("a".to_owned()); r.w.b.set("b".to_owned()); r.w.c.set("c".to_owned()); }];
    PDivider: Divider = [|_| {}];
    PBadge: Badge<String> = [|r| { r.w.set("new".to_owned()); }];
    PChip: Chip<String> = [|r| { r.w.set("tag".to_owned()); }];
    PAvatar: Avatar<String> = [|r| { r.w.set("AB".to_owned()); }];
    PIcon: Icon = [|r| r.w = Icon::new(Symbol::Play)];
    PProgress: ProgressBar = [|r| r.w.value = 0.5];
    PSpinner: Spinner = [|r| r.w.phase = 0.3];
    PSkeleton: Skeleton = [|r| r.w.phase = 0.3];
    // With axes and labels: a chart's font is read only there (M57/B30),
    // and a fixture without them measured `font_size` as unread.
    PBar: BarChart = [|r| { r.w = BarChart::new(&[1.0, 3.0, 2.0]); r.w.axes = true; r.w.labels = &["a", "b", "c"]; }];
    PLine: LineChart = [|r| { r.w = LineChart::new(&[1.0, 3.0, 2.0]); r.w.axes = true; r.w.labels = &["a", "b", "c"]; }];
    PPie: PieChart = [|r| r.w = PieChart::new(&[1.0, 3.0, 2.0])];
    // M80/T80.2: one of the three kinds that read `line_height`, and not
    // measured before it.
    PRich: RichText = [|r| r.w = RichText::new("probe words wrap")];
    // M80/T80.3: the other kind that reads `overflow`; its title is long
    // enough to be cut at either base's width, or the probe changes nothing.
    PAppBar: AppBar<String> = [|r| r.w = AppBar::new(LONG.to_owned())];
    // M82/T82.8: under the stand-in measurer it paints its fallback run, so
    // the fields its outline path reads (the colour, the size and weight)
    // are the ones measured here too.
    PVector: VectorText<String> = [|r| r.w = VectorText::new("turned".to_owned(), 30.0)];
    // M94/T94.12 (R-h-widgets-1): every kind below was declared and never
    // measured until the table was held to the source. Each is given the
    // states its paint branches on: open and closed, on and off.
    PSelectRow: fulgurite_widgets::select::Row<()> = [|r| r.w.label = "option".to_owned()];
    // `LONG`, as `PLabel`: a selectable lays out a label, and its
    // `overflow` has nothing to cut on a line that fits.
    PSelectable: Selectable<String> = [
        |r| r.w = Selectable::new(LONG.to_owned()),
        |r| { r.w = Selectable::new(LONG.to_owned()); r.w.select_all(); },
    ];
    PLabelled: Labelled<Fixed> = [|r| r.w = Labelled::new(Fixed { w: 16.0, h: 16.0 }, "remember")];
    PNumber: NumberInput = [|r| r.w = NumberInput::new(3.0, 0.0, 10.0, 1.0)];
    PSearchInput: SearchInput = [|r| r.w = SearchInput::new("query"), |r| r.w = SearchInput::new("")];
    PSearch: SearchField = [|r| r.w = SearchField::new("query"), |r| r.w = SearchField::new("")];
    PRange: RangeSlider = [|r| r.w = RangeSlider::new(0.2, 0.8)];
    POptions: OptionList<3> = [|r| r.w = OptionList::new(["one", "two", "three"])];
    PPickList: PickList<3> = [
        |r| r.w = PickList::new(["one", "two", "three"]),
        |r| { r.w = PickList::new(["one", "two", "three"]); r.w.open(); },
    ];
    PCombobox: Combobox<3> = [
        |r| r.w = Combobox::new(["one", "two", "three"]),
        |r| { r.w = Combobox::new(["one", "two", "three"]); r.w.open(); },
    ];
    PMenu: Menu<3> = [
        |r| r.w = Menu::new(["one", "two", "three"]),
        |r| { r.w = Menu::new(["one", "two", "three"]); r.w.open(); },
    ];
    PCommands: CommandList = [|r| r.w = CommandList::new(&COMMANDS)];
    PContext: ContextMenu<Label<String>> = [
        |r| r.w = ContextMenu::new(label("right-click me"), &COMMANDS),
        |r| { r.w = ContextMenu::new(label("right-click me"), &COMMANDS); r.w.open_at(4.0, 4.0); },
    ];
    PMenuBar: MenuBar = [
        |r| r.w = MenuBar::new(&BAR),
        |r| { r.w = MenuBar::new(&BAR); r.w.open(0, false); },
    ];
    PColorPad: Pad<COLOR, 0> = [|_| {}];
    PDatePad: Pad<DATE, 0> = [|_| {}];
    PTimePad: Pad<TIME, 0> = [|_| {}];
    PFilePad: Pad<FILE, 2> = [|r| r.w.set_files(["a.txt", "b.txt"])];
    PColor: Picker<COLOR, 0> = [|_| {}, |r| r.w.open()];
    PDate: Picker<DATE, 0> = [|_| {}, |r| r.w.open()];
    PTime: Picker<TIME, 0> = [|_| {}, |r| r.w.open()];
    PFile: Picker<FILE, 2> = [
        |r| r.w = Picker::new().with_files(["a.txt", "b.txt"]),
        |r| { r.w = Picker::new().with_files(["a.txt", "b.txt"]); r.w.open(); },
    ];
    PSplit: SplitPane<Label<String>, Label<String>> = [|r| r.w = SplitPane::new(label("left"), label("right"))];
    PVSplit: VSplitPane<Label<String>, Label<String>> = [|r| r.w = VSplitPane::new(label("top"), label("bottom"))];
    PCollapsible: Collapsible<Label<String>, String> = [
        |r| r.w = Collapsible::new("Details".to_owned(), label("body")),
        |r| { r.w = Collapsible::new("Details".to_owned(), label("body")); r.w.set_open(true); },
    ];
    PPanes: PaneGrid<Label<String>, Label<String>, Label<String>, Label<String>> =
        [|r| r.w = PaneGrid::new(label("a"), label("b"), label("c"), label("d"))];
    PTabs: Tabs<3> = [|r| r.w = Tabs::new(["One", "Two", "Three"])];
    PBottom: BottomNav<3> = [|r| r.w = BottomNav::new(["One", "Two", "Three"])];
    PRail: NavigationRail<3> = [|r| r.w = NavigationRail::new(["One", "Two", "Three"])];
    PPull: PullToRefresh<Label<String>> = [
        |r| r.w = PullToRefresh::new(label("pull me")),
        |r| { r.w = PullToRefresh::new(label("pull me")); r.w.refreshing = true; },
    ];
    PCard: Card<Label<String>> = [|r| r.w = Card::new(label("in a card"))];
    PPin: Pin<Label<String>> = [|r| r.w = Pin::new(label("pinned"), 8.0, 4.0)];
    PPop: Pop<(), Label<String>> = [|r| r.w = Pop::new(label("popped"))];
    PToast: Toast<String> = [
        |r| r.w = Toast::new("Saved".to_owned()),
        |r| { r.w = Toast::new("Saved".to_owned()); r.w.closable = true; },
    ];
    PTooltip: Tooltip<Label<String>, String> = [
        |r| r.w = Tooltip::new(label("anchor"), "a tip".to_owned()),
        |r| { r.w = Tooltip::new(label("anchor"), "a tip".to_owned()); r.w.tip.open = true; },
    ];
    PModal: Modal<Label<String>> = [
        |r| { r.w = Modal::new(label("panel")); r.w.open(); },
        |r| r.w = Modal::new(label("panel")),
    ];
    PSheet: Sheet<Label<String>> = [
        |r| { r.w = Sheet::new(label("panel")); r.w.open(); },
        |r| r.w = Sheet::new(label("panel")),
    ];
    PDrawer: Drawer<Label<String>> = [
        |r| { r.w = Drawer::new(label("panel")); r.w.open(); },
        |r| r.w = Drawer::new(label("panel")),
    ];
    PPages: Pagination = [|r| r.w = Pagination::new(5)];
    PTree: Tree<2> = [|r| r.w = Tree::new([Branch::new("root", 0), Branch::new("leaf", 1)])];
    PGrid: DataGrid<Label<String>, (), 2> = [|r| r.w = DataGrid::new(["Name", "Size"], 3, 20.0, bind_label)];
    PMarkdown: Markdown = [|r| r.w = Markdown::new("some **bold** words that wrap")];
    // The linked form: the same kind, focusable (its links take the
    // arrows), so the same seed must hold for what a focused one reads.
    PLinked: fulgurite_widgets::LinkedMarkdown<()> = [|r| r.w = fulgurite_widgets::LinkedMarkdown::linked("see [docs](https://a.example) **now**")];
    PEditor: RichTextEditor = [|r| r.w = RichTextEditor::new("edit **me**")];
    PPaint: PaintBox = [|r| r.w = PaintBox::new(paint_box)];
    PVideo: Video<()> = [|r| {
        r.w = Video::new(ImageId(1), Size { w: 40.0, h: 30.0 });
        r.w.duration_ms = 65_000;
        r.w.position_ms = 5_000;
    }];
    PTrack: SeekTrack = [|_| {}];
    #[cfg(feature = "shader")]
    PShader: fulgurite_widgets::ShaderView<16> = [|r| {
        r.w = fulgurite_widgets::ShaderView::default().sized(16.0, 16.0);
        r.w.set_uniforms(&[0x25, 0x63, 0xeb, 0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }];
}

/// What the probe's command list, context menu and menu bar offer.
const COMMANDS: [fulgurite::menu::MenuEntry; 2] =
    [fulgurite::menu::MenuEntry::new("Cut", 1), fulgurite::menu::MenuEntry::new("Copy", 2)];

const BAR: [fulgurite::menu::MenuSection; 2] = [
    fulgurite::menu::MenuSection { title: "File", entries: &COMMANDS },
    fulgurite::menu::MenuSection { title: "Edit", entries: &COMMANDS },
];

/// A paint box's drawing: a fill over its rect, which reads no style.
fn paint_box(p: &mut dyn fulgurite::Painter, r: [f32; 4]) {
    p.rect(r, Color(10, 120, 40, 255));
}

/// A label and bar text that does not fit one line at 400 px.
const LONG: &str = "probe text long enough that it cannot fit on one line at four hundred pixels wide";

/// **The `overflow` probe's setup** — M80/T80.3. Under `Wrap` the probe
/// text breaks onto more than one line at both bases' widths (`BASE`'s
/// fixed 200 px, `BASE_SHRINK`'s 400 px offer), measured by the stand-in
/// measurer `pass::layout` uses, so a `Clip` rule has a line to cut; with
/// the old "probe text" it fit, and `overflow` measured as unread on
/// `Label` whatever its layout did.
#[test]
fn wrapping_label_probes_wrap() {
    let mut m = fulgurite::BlockMetrics;
    let one = fulgurite::TextMeasure::measure_weighted(&mut m, LONG, 16.0, 400.0, f32::INFINITY).h;
    for (name, room) in [("BASE", 200.0), ("BASE_SHRINK", 400.0)] {
        let h = fulgurite::TextMeasure::measure_weighted(&mut m, LONG, 16.0, 400.0, room).h;
        let lines = (h / one).round();
        println!("{name}: probe text at {room} px -> {lines} lines under Wrap (one line {one} px; bound > 1)");
        assert!(lines > 1.0, "{name}: the probe text fits one line, so `overflow` has nothing to cut");
    }
}

/// **A size limit is judged as the axis it limits** (M63/T63.1,
/// `Patch::fields`), so no `Fields` bit of its own is declared, and this is
/// what holds that true: every kind declaring `WIDTH` must move under a
/// `max-width` below both bases' widths, and every kind declaring `HEIGHT`
/// under a `max-height`, in at least one setup and base. A kind that reads
/// its width without going through `ops::within_own_size` and
/// `ops::resolve_self` fails here, and the lint would otherwise stay silent
/// on a limit that does nothing. Answers how many axes it probed.
fn limits_honoured<R: Widget + Node + Default>(setups: &[fn(&mut R)], wrong: &mut Vec<String>) -> usize {
    let seed: Seed = R::SEEDS[probe_index::<R>()];
    let mut probed = 0;
    for (field, limit, name) in [
        (Fields::WIDTH, Patch::new().max_width(120.0), "max-width"),
        (Fields::HEIGHT, Patch::new().max_height(30.0), "max-height"),
    ] {
        if !seed.reads.contains(field) {
            continue;
        }
        probed += 1;
        let moved = setups.iter().any(|setup| {
            [BASE, BASE_SHRINK].into_iter().any(|base| {
                let base = Rule::new(Selector::Id("probe"), base);
                let a = render(*setup, &[base], Scenario::Plain);
                let b = render(*setup, &[base, Rule::new(Selector::Id("probe"), limit)], Scenario::Plain);
                (a.0, a.1, &a.2) != (b.0, b.1, &b.2)
            })
        });
        if !moved {
            wrong.push(format!("{}: declares {} and a `{name}` rule changes nothing", seed.kind, names(field)));
        }
    }
    probed
}

#[test]
fn every_kind_that_reads_its_size_honours_its_size_limits() {
    let (probed, wrong) = all_limits();
    let (wrong, pending) = split_pending(wrong, LIMIT_PENDING);
    for w in &pending {
        println!("pending: {w}");
    }
    println!("{probed} declared axes probed under a limit; {} ignore it (bound 0), {} pending", wrong.len(), pending.len());
    assert!(probed > 40, "setup: only {probed} axes were probed");
    assert!(wrong.is_empty(), "a kind ignores its size limits:\n{}", wrong.join("\n"));
    let stale: Vec<&&str> = LIMIT_PENDING.iter().filter(|k| !pending.iter().any(|w| w.starts_with(&format!("{k}:")))).collect();
    assert!(stale.is_empty(), "a pending kind honours its limits now; take it off `LIMIT_PENDING`: {stale:?}");
}

/// **The masks the full table showed wrong, until each is fixed** —
/// M94/T94.12. Measuring all 81 kinds found these disagreeing; each is
/// taken off by the commit that fixes its widget, which is how that commit
/// shows its own red. A kind on the list that agrees fails the test too, so
/// the list cannot outlive its fixes. Empty when T94.12 is done.
const MASK_PENDING: &[&str] = &[
    "selectrow", "selectable", "labelled", "numberinput", "searchfield", "optionlist",
    "commandlist", "contextmenu", "menubar", "colorpad", "datepad", "timepad", "filepad",
    "collapsible", "tabs", "bottomnav", "navigationrail", "pulltorefresh", "card",
    "toast", "tooltip", "pagination", "tree", "datagrid", "markdown", "paintbox", "video",
    "videotrack",
];

/// The same for [`every_kind_that_reads_its_size_honours_its_size_limits`].
const LIMIT_PENDING: &[&str] = &["contextmenu", "tooltip"];

/// `wrong`'s lines split into those of kinds not pending and those pending.
fn split_pending(wrong: Vec<String>, pending: &[&str]) -> (Vec<String>, Vec<String>) {
    wrong.into_iter().partition(|w| !pending.iter().any(|k| w.starts_with(&format!("{k}:"))))
}

fn names(f: Fields) -> String {
    f.names().collect::<Vec<_>>().join(", ")
}

#[test]
fn every_kind_declares_exactly_the_fields_its_output_reads() {
    let rows = all_kinds();
    let mut wrong = Vec::new();
    for (kind, declared, measured) in &rows {
        println!("{kind:<12} measured: {}", names(*measured));
        let lies = declared.minus(*measured);
        let omits = measured.minus(*declared);
        if !lies.is_empty() || !omits.is_empty() {
            wrong.push(format!(
                "{kind}: declares unread [{}]; omits read [{}]",
                names(lies),
                names(omits)
            ));
        }
    }
    let (wrong, pending) = split_pending(wrong, MASK_PENDING);
    for w in &pending {
        println!("pending: {w}");
    }
    println!("{} kinds measured; {} disagree (bound 0), {} pending", rows.len(), wrong.len(), pending.len());
    assert!(wrong.is_empty(), "Seed::reads disagrees with the output:\n{}", wrong.join("\n"));
    let stale: Vec<&&str> = MASK_PENDING.iter().filter(|k| !pending.iter().any(|w| w.starts_with(&format!("{k}:")))).collect();
    assert!(stale.is_empty(), "a pending kind's mask agrees now; take it off `MASK_PENDING`: {stale:?}");
}

#[path = "support/kinds.rs"]
mod source_kinds;

/// **Kinds the table does not measure, each with its reason** — M94/T94.12.
/// An entry here is a claim the coverage test holds both ways: the kind
/// must exist in the source, and must not also be in the table.
const NOT_MEASURED: &[(&str, &str)] = &[
    (
        "vacant",
        "private to `fulgurite::hatch`: an empty `Dyn`'s placeholder row, which no \
         application can construct or place, so no probe can hold it",
    ),
    #[cfg(not(feature = "shader"))]
    ("shaderview", "behind this crate's `shader` feature, off in this build; measured when it is on"),
];

/// **The table names every kind the framework ships** — M94/T94.12
/// (R-h-widgets-1). The table said "every kind in both crates" and held
/// 38 of 86; the three masks that lied were all in the unmeasured half.
/// The kinds are read from the source (`support/kinds.rs`), not listed
/// from memory, so a new widget that is not given a row fails here.
#[test]
fn the_table_names_every_kind_the_framework_ships() {
    let source = source_kinds::framework_kinds();
    let table = table_kinds();
    let exempt: Vec<&str> = NOT_MEASURED.iter().map(|(k, _)| *k).collect();
    let missing: Vec<String> = source
        .iter()
        .filter(|(k, _)| !table.contains(&k.as_str()) && !exempt.contains(&k.as_str()))
        .map(|(k, sites)| format!("{k} ({})", sites.join(", ")))
        .collect();
    let stale: Vec<&str> = exempt.iter().copied().filter(|k| !source.contains_key(*k) || table.contains(k)).collect();
    let covered = source.keys().filter(|k| table.contains(&k.as_str())).count();
    println!(
        "{covered} of {} framework kinds in the table, {} exempt, {} missing (bound 0); {} table rows",
        source.len(),
        exempt.len(),
        missing.len(),
        table.len()
    );
    assert!(source.len() > 60, "setup: only {} kinds read from the source", source.len());
    assert!(stale.is_empty(), "an exemption names a kind the source lacks or the table measures: {stale:?}");
    assert!(missing.is_empty(), "{} kind(s) with no row in `kinds!`:\n{}", missing.len(), missing.join("\n"));
}
