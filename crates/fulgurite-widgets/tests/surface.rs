//! M27/T27.4 — `Card`, `Toast`, `Tooltip`.
//!
//! Four claims, and the first is the one this repository keeps paying
//! for when it is skipped:
//!
//! 1. **A handler inside a wrapper runs.** `Dyn` shipped without this
//!    and every control inside an island was dead — hit-testable,
//!    hoverable, pressable, and wired to nothing. Nothing that stopped
//!    at "it paints" could see it.
//! 2. **A card looks like a card with no stylesheet.** A widget whose
//!    `defaults` leave it transparent is a container with a different
//!    name, and a transparent control has nothing for `pressed_dim` to
//!    scale — a third of the showcase's "clicking does nothing".
//! 3. **A tooltip opens on a hover of its *content*.** `dispatch` marks
//!    the deepest node it hits, so a tip keyed on the wrapper's own
//!    `hovered` never appears.
//! 4. **A tooltip is not a hit target.** One that swallowed the pointer
//!    would close the instant it opened, because the content underneath
//!    would stop being hovered.

use fulgurite::display::{Cmd, DisplayList};
use fulgurite::event::{Event, EventCtx, Handlers, NodeSel};
use fulgurite_widgets::ops::Button;
use fulgurite::prelude::*;
use fulgurite::widget::Node;
use fulgurite::{pass, Constraints, NodeState, Point};
use fulgurite_widgets::{Card, Toast, Tooltip};

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 300.0 };

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("card")]
    card: Card<Button<App, &'static str>>,
    #[widget_id("tip")]
    tip: Tooltip<Button<App, &'static str>>,
}

#[derive(Default)]
struct App {
    ui: Ui,
    clicks: u32,
}

impl fulgurite::event::App for App {
    // M33: this app keeps handlers on the whole of itself.
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    // M28/T28.2: this fixture defers no work. `Never` is
    // uninhabited, so nothing can be sent and `apply` cannot
    // be called.
    type Msg = fulgurite::event::Never;
    fn apply(_: &mut Self, m: Self::Msg) -> bool {
        match m {}
    }
    type Tree = Ui;
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
}

fn bump(a: &mut App, _: &EventCtx) {
    a.clicks += 1;
}

struct F {
    app: App,
    styles: Vec<Style>,
    st: Vec<NodeState>,
    input: fulgurite::event::InputState,
}

impl F {
    fn new() -> Self {
        let mut app = App::default();
        app.ui.card.content.label = "on the card";
        app.ui.card.content.on_click = Some(bump);
        app.ui.tip.content.label = "hover me";
        app.ui.tip.content.on_click = Some(bump);
        app.ui.tip.tip.content = Toast::new("the tip");
        let styles = pass::default_styles(&app.ui);
        let mut f = F {
            app,
            styles,
            st: vec![NodeState::default(); <Ui as Widget>::NODE_COUNT],
            input: Default::default(),
        };
        f.frame();
        f
    }

    fn frame(&mut self) {
        pass::layout(&mut self.app.ui, &self.styles, &mut self.st, VIEW);
    }

    fn send(&mut self, ev: Event) {
        pass::dispatch(&mut self.app, &self.styles, &mut self.st, &mut self.input, &ev);
        self.frame();
    }

    /// Hover intent, as the host sends it once the pointer has rested
    /// (M57/B35): the tip waits for it.
    fn rest(&mut self) {
        if let Some(n) = self.input.hovered {
            let mut c = pass::Consumed::default();
            // Unmarked on purpose: `frame` lays every node out again.
            let _ = pass::deliver(&mut self.app, n, Event::Linger, fulgurite::event::Mods::NONE, None, &mut c);
        }
        self.frame();
    }

    fn idx(&self, wid: &str) -> usize {
        <Ui as Widget>::SUB_TABLE.iter().position(|d| d.wid == wid).expect("wid")
    }

    fn centre(&self, i: usize) -> (f32, f32) {
        let s = &self.st[i];
        (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
    }

    fn paint(&self) -> DisplayList {
        let mut l = DisplayList::new();
        Node::paint(&self.app.ui, &self.st, 0, &mut l);
        l
    }
}

/// (1) The claim `Dyn` failed.
#[test]
fn a_button_on_a_card_reaches_the_application() {
    let mut f = F::new();
    let card = f.idx("card");
    // The button is the card's only child.
    let (x, y) = f.centre(card + 1);
    f.send(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    f.send(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
    assert_eq!(f.app.clicks, 1, "the handler under the card never ran");
}

/// And directly, because a click can land for the wrong reason: the
/// wrapper must *route*, and node 0 must not answer for its content.
#[test]
fn the_wrapper_routes_and_does_not_answer_for_itself() {
    let f = F::new();
    assert!(
        Handlers::<App>::handler(&f.app.ui.card, NodeSel { i: 0, inner: None }).is_none(),
        "the card answered a handler for its own node"
    );
    assert!(
        Handlers::<App>::handler(&f.app.ui.card, NodeSel { i: 1, inner: None }).is_some(),
        "the card did not route to the button on it"
    );
}

/// (2) A card is visible without a stylesheet.
#[test]
fn a_card_paints_a_surface_from_its_defaults() {
    let f = F::new();
    let card = f.idx("card");
    let r = fulgurite::ops::rect_of(&f.st[card]);
    let list = f.paint();
    let fills: Vec<&Cmd> = list
        .cmds
        .iter()
        .filter(|c| matches!(c, Cmd::RoundedRect { rect, color, .. }
                             if *rect == r && color.3 > 0))
        .collect();
    assert!(
        !fills.is_empty(),
        "the card painted no opaque fill at its own rect — it is a transparent \
         container with a different name; commands were {:?}",
        list.cmds.len()
    );
    let shadows = list.cmds.iter().filter(|c| matches!(c, Cmd::Shadow { .. })).count();
    assert!(shadows > 0, "a card with no shadow is a rectangle");
    // The padding is real, not decorative: the button must be inset.
    let inner = fulgurite::ops::rect_of(&f.st[card + 1]);
    assert!(
        inner[0] > r[0] && inner[1] > r[1],
        "the card's content is not inset by its padding: content {inner:?} in {r:?}"
    );
}

/// (3) The tip opens on a hover of the *content*.
#[test]
fn a_tooltip_opens_when_its_content_is_hovered() {
    let mut f = F::new();
    assert!(!f.app.ui.tip.is_open(), "the tip is open before anything was hovered");
    let tip = f.idx("tip");
    // The wrapper's own node is never marked hovered; the button is.
    let (x, y) = f.centre(tip + 1);
    f.send(Event::PointerMove { x, y });
    f.rest();
    assert!(
        f.app.ui.tip.is_open(),
        "hovering the content did not open the tip — the wrapper's own `hovered` \
         is never set, because dispatch marks the deepest node it hits"
    );
    // And it closes when the pointer leaves.
    f.send(Event::PointerMove { x: 0.0, y: 0.0 });
    assert!(!f.app.ui.tip.is_open(), "the tip stayed open after the pointer left");
}

/// (4) The tip is not a hit target.
#[test]
fn the_tip_does_not_take_the_pointer() {
    let mut f = F::new();
    let tip = f.idx("tip");
    let (x, y) = f.centre(tip + 1);
    f.send(Event::PointerMove { x, y });
    f.rest();
    assert!(f.app.ui.tip.is_open(), "setup: the tip is not open, so this proves nothing");
    // With the tip open and overlapping, the same point must still find
    // the content — a tip that took the hit would close itself.
    let hit = Node::hit(&f.app.ui, &f.st, 0, x, y).expect("something under the pointer");
    assert_eq!(
        hit.node as usize,
        tip + 1,
        "the pointer landed on node {} instead of the tooltip's content ({})",
        hit.node,
        tip + 1
    );
}

/// A `Toast` draws its text on its own ground, with no sheet.
#[test]
fn a_toast_paints_text_on_a_filled_pill() {
    let mut t: Toast = Toast::new("saved");
    let styles = vec![<Toast as Widget>::type_defaults(); <Toast as Widget>::NODE_COUNT];
    let mut st = vec![NodeState::default(); <Toast as Widget>::NODE_COUNT];
    let mut m = fulgurite::cx::BlockMetrics;
    let mut cx = fulgurite::LayoutCx::new(&mut m);
    Node::layout(&mut t, &mut cx, VIEW, &styles, &mut st, 0);
    Node::place(&mut t, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    let mut l = DisplayList::new();
    Node::paint(&t, &st, 0, &mut l);
    let fills = l.cmds.iter().filter(|c| matches!(c, Cmd::RoundedRect { color, .. } if color.3 > 0));
    assert_eq!(fills.count(), 1, "a toast with no ground is text on the page");
    let texts: Vec<&str> = l
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { text, .. } => Some(l.str_of(*text)),
            _ => None,
        })
        .collect();
    assert_eq!(texts, vec!["saved"], "the toast's text is not what it was given");
    // Fits its text plus its padding, rather than filling the window.
    assert!(
        st[0].size.w < VIEW.max_w,
        "the toast is {}px wide in a {}px window — it is not shrinking to its text",
        st[0].size.w, VIEW.max_w
    );
}

/// Lay `w` out alone at `max_w` with its defaults, paint it, and answer,
/// for its one text command: (where the text starts against where the
/// padding ends, the lines the text needs at the width it is painted in
/// against the height the box gave it).
fn text_room<W: Widget + Node>(w: &mut W, extra: f32, max_w: f32) -> ((f32, f32), (f32, f32)) {
    use fulgurite::TextMeasure;
    // One row per node of its table: a toast has its × (M97/T97.7).
    let styles = vec![<W as Widget>::type_defaults(); W::NODE_COUNT];
    let mut st = vec![NodeState::default(); W::NODE_COUNT];
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(w, &mut cx, Constraints { max_w, ..VIEW }, &styles, &mut st, 0);
    }
    Node::place(w, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    let mut l = DisplayList::new();
    Node::paint(w, &st, 0, &mut l);
    let (rect, text, size, weight) = l
        .cmds
        .iter()
        .find_map(|c| match c {
            Cmd::Text { rect, text, size, weight, .. } => Some((*rect, l.str_of(*text).to_string(), *size, *weight)),
            _ => None,
        })
        .expect("setup: no text was painted");
    let p = styles[0].padding;
    let r = fulgurite::ops::rect_of(&st[0]);
    // The width the text is laid into: its command's, or the room inside
    // the padding when the command is wider (a centred label's rect may
    // reach the box's edge so a sub-pixel never wraps it).
    let inner = (r[2] - p.right - extra) - (r[0] + p.left);
    let painted_w = (rect[2] - rect[0]).min(inner);
    let needs = m.measure_weighted(&text, size, weight, painted_w).h;
    ((rect[0], r[0] + p.left), (needs, (r[3] - p.bottom) - (r[1] + p.top)))
}

/// **A wrapping text is measured in the room it is painted in** —
/// R-h-widgets-4. `Toast::layout` measured its text at the whole offer
/// and painted it inside the padding and the close button's column, so a
/// message that wraps needed more lines than its box was given, and the
/// last was cut by the text clip (D11). `Label` measures in the offer
/// less its padding (`labelled.rs`'s `room`); the siblings that measure
/// at the offer are checked beside it: `Badge`, `Chip` and `Button` paint
/// their text at its measured width, so a text measured at the whole
/// offer starts inside the left padding instead of losing a line.
#[test]
fn a_wrapping_text_is_measured_in_the_room_it_is_painted_in() {
    let long = "a toast message long enough to wrap at two hundred pixels so its measured and painted lines differ";
    let mut bad = Vec::new();
    for closable in [false, true] {
        let mut t: Toast<&'static str> = Toast::new(long);
        t.closable = closable;
        let extra = if closable { Toast::<&'static str>::CLOSE_W } else { 0.0 };
        let ((x, left), (needs, given)) = text_room(&mut t, extra, 200.0);
        println!("toast closable={closable}: text at x {x} (padding ends {left}); needs {needs} px of lines, given {given}");
        if needs > given + 0.5 || x < left - 0.5 {
            bad.push(format!("toast closable={closable}: needs {needs} given {given}, x {x} < {left}"));
        }
    }
    let mut b: fulgurite_widgets::Badge<&'static str> = fulgurite_widgets::Badge::new(long);
    let mut c: fulgurite_widgets::Chip<&'static str> = fulgurite_widgets::Chip::new(long);
    c.removable = true;
    let mut btn: Button<App, &'static str> = Button::default();
    btn.label = long;
    for (name, r) in [
        ("badge", text_room(&mut b, 0.0, 200.0)),
        ("chip", text_room(&mut c, fulgurite_widgets::Chip::<&'static str>::REMOVE_W, 200.0)),
        ("button", text_room(&mut btn, 0.0, 200.0)),
    ] {
        let ((x, left), (needs, given)) = r;
        println!("{name}: text at x {x} (padding ends {left}); needs {needs} px of lines, given {given}");
        if needs > given + 0.5 || x < left - 0.5 {
            bad.push(format!("{name}: needs {needs} given {given}, x {x} < {left}"));
        }
    }
    assert!(bad.is_empty(), "text measured outside the room it is painted in: {bad:?}");
}

/// **A menu row reads no padding, so its default has none** — M94c's
/// extra item. R-h-close-2 (M94/T94.12) stopped `selectrow` declaring
/// `PADDING`, since a row fills its box and centres its label, and kept
/// the default `left 14, right 10` that nothing was then said to read.
/// The row is painted with its default padding, with none, and with
/// 40 px a side, a short label and one that wraps at the row's width:
/// all three must paint the same, or the padding is read after all.
#[test]
fn a_menu_row_paints_the_same_whatever_its_padding() {
    type Row = Button<App, &'static str, true>;
    let paint = |label: &'static str, pad: Option<fulgurite::Edges>| {
        let mut r: Row = Row::default();
        r.label = label;
        let mut styles = vec![<Row as Widget>::type_defaults()];
        if let Some(p) = pad {
            styles[0].padding = p;
        }
        let mut st = vec![NodeState::default()];
        let mut m = fulgurite::cx::BlockMetrics;
        {
            let mut cx = fulgurite::LayoutCx::new(&mut m);
            let lim = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 30.0 };
            Node::layout(&mut r, &mut cx, lim, &styles, &mut st, 0);
        }
        Node::place(&mut r, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
        let mut l = DisplayList::new();
        Node::paint(&r, &st, 0, &mut l);
        format!("{:?}", l.cmds)
    };
    let defaults = <Row as Widget>::type_defaults().padding;
    println!("selectrow's default padding: {defaults:?}");
    let mut moved = Vec::new();
    for label in ["Medium", "an option label long enough to wrap inside a two hundred pixel row"] {
        let base = paint(label, None);
        for (name, p) in [("none", fulgurite::Edges::all(0.0)), ("40 a side", fulgurite::Edges::all(40.0))] {
            if paint(label, Some(p)) != base {
                moved.push(format!("{label:?}: padding {name} paints differently from the default"));
            }
        }
    }
    assert!(moved.is_empty(), "a menu row's padding moved what it paints: {moved:?}");
    assert_eq!(defaults, fulgurite::Edges::all(0.0), "a menu row keeps a padding default nothing reads");
}

/// **A duration already run out shows the toast for that long: not at
/// all** — M96/T96.16 (R-j-widgets-4). `show` filtered a non-positive
/// duration into `None`, which is "until hidden", so a computed duration
/// that reached 0 or went negative showed the toast forever, and
/// `remaining_ms` answered `None`, so the application scheduled no wake to
/// hide it.
#[test]
fn a_toast_shown_for_no_time_goes_at_the_next_tick() {
    for ms in [0.0, -250.0] {
        let mut t: Toast = Toast::new("saved");
        t.show(Some(ms));
        let (counting, left) = (t.is_counting(), t.remaining_ms());
        let gone = t.tick(16.0);
        println!("show(Some({ms})): counting {counting}, remaining {left:?}; tick(16) -> went away {gone}, shown {}", t.is_shown());
        assert_eq!(left, Some(0.0), "show(Some({ms})) leaves no wake for the application to schedule");
        assert!(gone && !t.is_shown(), "show(Some({ms})) kept the toast after a tick");
    }
    // The accept direction: a positive duration counts, and untimed stays.
    let mut t: Toast = Toast::new("saved");
    t.show(Some(100.0));
    assert!(!t.tick(16.0) && t.is_shown(), "a 100 ms toast went at 16 ms");
    t.show(None);
    assert!(!t.tick(1e6) && t.is_shown(), "an untimed toast went away");
}
