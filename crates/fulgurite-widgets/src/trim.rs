//! The small furniture: a divider, a badge, a chip, an avatar, an icon.
//!
//! All five are leaves. Between them they cover the thing a static tree
//! is *good* at — a widget whose whole appearance is a function of one
//! value and its own box, with no children to splice and no depth to
//! carry.

use fulgurite::desc::{NodeDesc, NodeState, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::ops::{record_painted, rect_of, resolve_self};
use fulgurite::style::{Edges, Length, Seed, Style};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, Event, LayoutCx, Point, Size, TextStorage};

/// One node, no children, not focusable — the shape every widget in this
/// file has.
const LEAF: &[NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];

/// A hairline divider.
///
/// **Named `Divider`, where Lumen calls it `Rule`.** `fulgurite::Rule`
/// is already a *stylesheet* rule and is in the prelude, so a widget of
/// that name would collide in every file that writes `use
/// fulgurite::prelude::*` — which is every file. A widget set is
/// allowed to differ from its model where the model's name is taken.
///
/// **Its thickness is `Style::height`, not a field**, so a stylesheet
/// sets it and a theme can set it once for every rule in an
/// application. The default is 1 logical pixel.
///
/// **It inks its own thickness wherever layout puts it**: a divider `t`
/// logical px thick inks exactly `max(1, nearest(t · scale))` whole device
/// rows, at any scale and any position (decided 2026-11-12;
/// `crates/fulgurite-shell/tests/pixel_snap.rs`). Every other shape's
/// edges are snapped independently where logical becomes physical, ties
/// to even, so a 1 px rect centred on a half pixel inks one row or two by
/// parity (M91/T91.30, `fulgurite::Scaled`); a rule that is sometimes
/// twice as thick as its neighbour is the one place that shows. So
/// `paint` snaps the thin axis itself, as origin and extent
/// (`fulgurite::display::snap_extent`): the top edge takes the row the
/// shared-edge rule gives it, so it never newly overlaps the sibling
/// above, and the bottom is the thickness below that. The background,
/// the fill and the border all draw that one rect.
///
/// **Only the thin axis**, the shorter of the box's two (the height when
/// they are equal), so a stylesheet that turns it into a vertical rule
/// gets the same in columns. The long axis keeps `Scaled`'s edge rule:
/// origin-and-extent there could end the rule one device pixel short of,
/// or over, a sibling that starts where its box ends. The same pixel can
/// open under the thin axis's far edge (a row of page between the rule
/// and a sibling flush below it, never an overlap above); a hairline's
/// neighbours are usually spacing, and a constant thickness was judged
/// worth it.
///
/// `paint` is not told the scale, so `layout` keeps it from its context.
pub struct Divider {
    /// The display scale `layout` last ran at; `paint` needs it to find
    /// the device grid. A scale change marks the whole tree
    /// (`Host::set_scale`), so it cannot go stale.
    scale: f32,
}

impl Default for Divider {
    fn default() -> Self {
        Divider { scale: 1.0 }
    }
}

impl Widget for Divider {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    /// Its size is its style's. Nothing about a divider comes from
    /// content.
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = LEAF;

    const KIND: &'static str = "rule";

    fn type_defaults() -> Style {
        Style {
            width: Length::FILL,
            height: Length::Fixed(1.0),
            background: Color(0xd8, 0xdd, 0xe6, 0xff),
            ..Style::default()
        }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::BACKGROUND,
            fulgurite::style::Fields::BORDER,
            fulgurite::style::Fields::BACKGROUND_FILL,
            fulgurite::style::Fields::RADIUS,
        ])).with_roles(fulgurite::style::SeedRoles::NONE.background(fulgurite::style::Role::Track))];
}

impl Node for Divider {
    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        let size = resolve_self(limits, &me, Size { w: 0.0, h: 1.0 });
        self.scale = cx.scale();
        record_painted(st, i, limits, size, &me)
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        if st[i].size.w <= 0.0 || st[i].size.h <= 0.0 {
            return;
        }
        // The thin axis as origin and extent on the device grid (the
        // type's rustdoc); a copy of the state, so the fill and the
        // border read the same rect the background draws.
        let mut one = [st[i]];
        let s = &mut one[0];
        if s.size.h <= s.size.w {
            let (a, b) = fulgurite::display::snap_extent(s.pos.y, s.size.h, self.scale);
            (s.pos.y, s.size.h) = (a, b - a);
        } else {
            let (a, b) = fulgurite::display::snap_extent(s.pos.x, s.size.w, self.scale);
            (s.pos.x, s.size.w) = (a, b - a);
        }
        let (st, s) = (&one[..], &one[0]);
        fulgurite::ops::fill(st, 0, out);
        out.rounded_rect(rect_of(s), s.bg, s.radius);
        fulgurite::ops::border(st, 0, out);
    }

    // **No role and no value, on purpose** (M48/T48.6): a divider is
    // decoration and has nothing to announce, so it stays
    // `GenericContainer`, and the coverage walk in
    // `fulgurite-agent/tests/tree_fields.rs` allows it by name with this
    // reason. It does have an `observe`, below, and that is not dead
    // code: it publishes the node as hidden (M57/D7). This comment said
    // "no `observe`" above that impl until M91 (R-l-53).
    fulgurite::leaf_common!(Divider, 0, nohit);

    fulgurite::a11y_items! {
    /// **Hidden from a reader on purpose** — M57/D7. It is layout, not
    /// content; published as a nameless `GenericContainer` it read as a
    /// control that says nothing, and the live accessibility sweep
    /// flagged every filler in the showcase's grid rows.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_hidden();
    }
    }
}

/// A small pill of text: a count, a status, a tag.
///
/// The text is a presentation copy — bind it. `Badge` shrinks to fit it,
/// which is the one thing here that is not rigid.
pub struct Badge<S: TextStorage = &'static str> {
    /// What it reads. Bind it; the widget never writes it.
    pub text: S,
    /// The text's measured box, keyed on a fold of its bytes.
    ///
    /// **It had none** until M26/T26.8: this widget shaped on every
    /// layout, which `--bin bindings` measured at ~410 ns against a
    /// 4.97 ns memo hit — a still frame paying a full shape for text
    /// nobody touched. `text` is a plain public field the application
    /// binds, so a hash of it stands in for the dirty bit a `Label` has
    /// (`fulgurite::text::FoldedText`).
    measured: fulgurite::text::FoldedText,
}

impl<S: TextStorage> Default for Badge<S> {
    fn default() -> Self {
        Badge { text: S::default(), measured: fulgurite::text::FoldedText::new() }
    }
}

impl<S: TextStorage> Badge<S> {
    /// **A constructor, because the memo is private** (M26/T26.8).
    /// `Badge { text }` was the spelling until this widget had a memo
    /// to keep; `Label` has had `new` since it had one.
    pub fn new(text: S) -> Self {
        Badge { text, measured: fulgurite::text::FoldedText::new() }
    }

    /// Replace the text, and answer whether it changed. Named `set`
    /// like `Label`'s, so the two are interchangeable at a call site.
    pub fn set(&mut self, text: S) -> bool {
        let changed = self.text.as_ref() != text.as_ref();
        self.text = text;
        changed
    }
}

impl<S: TextStorage> Widget for Badge<S> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    /// **False**, and that is the interesting one. A badge's width comes
    /// from its text, so a text change is a relayout boundary — saying
    /// `true` here would let a changed count keep the old box and clip.
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = LEAF;

    const KIND: &'static str = "badge";

    fn type_defaults() -> Style {
        Style {
            width: Length::Shrink,
            height: Length::Shrink,
            // **Red and round, which is what a badge is.** Lumen's is
            // a notification count sitting on a label, and every system
            // draws that in an alert colour — a blue pill reads as a
            // tag, which is what `Chip` is for. The radius is clamped to
            // half the height in `paint`, so a one- or two-character
            // count comes out circular and a longer one a pill.
            radius: 999.0,
            padding: Edges { left: 7.0, right: 7.0, top: 2.0, bottom: 2.0 },
            background: Color(0xd9, 0x30, 0x25, 0xff),
            color: Color(0xff, 0xff, 0xff, 0xff),
            font_size: 12.0,
            font_weight: 700.0,
            ..Style::default()
        }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::PADDING,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
            fulgurite::style::Fields::BACKGROUND,
            fulgurite::style::Fields::BORDER,
            fulgurite::style::Fields::BACKGROUND_FILL,
            fulgurite::style::Fields::RADIUS,
            fulgurite::style::Fields::FONT_SIZE,
            fulgurite::style::Fields::FONT_WEIGHT,
        ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::OnDanger).background(fulgurite::style::Role::Danger))];
}

impl<S: TextStorage> Node for Badge<S> {
    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        let text = self.text.as_ref();
        // In the offer less the padding, where it is painted (R-h-widgets-4,
        // `Toast`'s sibling): measured at the whole offer, a text that
        // wraps started inside the left padding.
        let room = crate::ops::text_room(limits, &me);
        let key = fulgurite::text::MeasureKey::new(cx, room, limits.max_h, &me);
        let m = self.measured.get_or(key, text, || {
            cx.text.measure_weighted(text, me.font_size, me.font_weight, room)
        });
        let mut content = Size { w: m.w + me.padding.horizontal(), h: m.h + me.padding.vertical() };
        // **Never narrower than tall** — M57/B1. The rustdoc promises a
        // one- or two-character count comes out circular, and nothing made
        // it so: "3" was round only because the digit is narrow, and "12"
        // was a pill (`docs/widget-audit.md`, Badge).
        if content.w < content.h {
            content.w = content.h;
        }
        let size = resolve_self(limits, &me, content);
        record_painted(st, i, limits, size, &me)
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = rect_of(s);
        if r[2] <= r[0] || r[3] <= r[1] {
            return;
        }
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, s.radius.min((r[3] - r[1]) / 2.0));
        fulgurite::ops::border(st, i, out);
        // Centred on the measured text, not drawn from the inner left —
        // which is only centred when nothing widened the box (B1 does).
        let m = self.measured.size();
        let x = r[0] + ((r[2] - r[0]) - m.w).max(0.0) / 2.0;
        out.text_weighted([x, r[1] + s.pad.1, x + m.w, r[3] - s.pad.3], self.text.as_ref(), s.font_size, s.font_weight, s.fg);
    }

    fulgurite::a11y_items! {
    /// What it reads — M48/T48.6 (R13-F4): it had no `observe`, so the agent
    /// saw a `GenericContainer` with no text.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::Label);
        node.set_value(self.text.as_ref());
    }
    }

    fulgurite::leaf_common!(Badge<S>, 0, nohit);
}

/// A compact control: a filter tag that can be selected, a token that
/// can be removed.
///
/// **It is a control, where [`Badge`] is a label** — M57/B2. This rustdoc
/// advertised "a selected value, a removable token" while the widget was
/// `nohit` with no handlers, so neither could happen
/// (`docs/widget-audit.md`, Chip). Now:
///
/// - `selected` is **controlled**, following `Toggle`'s precedent: the
///   application owns the flag, `on_click` flips it, and a binding writes
///   the copy back. A selected chip is tinted and outlined in its text
///   colour.
/// - `removable` adds a trailing × of [`Chip::REMOVE_W`] px. A click
///   that begins and ends on it runs `on_remove` instead of `on_click`.
/// - Both handlers are optional, and a chip with neither lets a click
///   through to whatever holds it. It is focusable either way — a static
///   tag with no behaviour is a [`Badge`].
///
/// Enter and Space activate `on_click`, as on a button; the keyboard has
/// no remove, because activation is the pass's and it runs one handler.
pub struct Chip<T: TextStorage = &'static str, S: 'static = ()> {
    /// What it reads. Bind it.
    pub text: T,
    /// Whether it reads as selected. A presentation copy — bind it.
    pub selected: bool,
    /// Whether it carries a trailing ×.
    pub removable: bool,
    /// Run on a click, Enter or Space.
    pub on_click: Option<fn(&mut S, &fulgurite::EventCtx)>,
    /// Run on a click on the ×.
    pub on_remove: Option<fn(&mut S, &fulgurite::EventCtx)>,
    /// Whether the gesture in flight is on the ×: set by the press and
    /// the release, read by [`Handlers::handler`](fulgurite::event::Handlers),
    /// which pass 2 asks after pass 1 has run.
    on_x: bool,
    /// Its own width, for which part a press is on.
    width: f32,
    /// Its resolved right padding, kept from `layout`: the × is drawn
    /// inside it, so the press zone has to be measured from it too. A
    /// literal 8 px stood here until M91 (R-widgets-other-2), and a chip
    /// styled `padding-right: 24px` ran `on_click` for a press on its ×.
    pad_right: f32,
    /// The text's measured box, keyed on a fold of its bytes.
    ///
    /// **It had none** until M26/T26.8: this widget shaped on every
    /// layout, which `--bin bindings` measured at ~410 ns against a
    /// 4.97 ns memo hit — a still frame paying a full shape for text
    /// nobody touched. `text` is a plain public field the application
    /// binds, so a hash of it stands in for the dirty bit a `Label` has
    /// (`fulgurite::text::FoldedText`).
    measured: fulgurite::text::FoldedText,
}

impl<T: TextStorage, S: 'static> Default for Chip<T, S> {
    fn default() -> Self {
        Chip::new(T::default())
    }
}

impl<T: TextStorage, S: 'static> Chip<T, S> {
    /// The ×'s width, inside the right padding.
    pub const REMOVE_W: f32 = 18.0;

    /// **A constructor, because the memo is private** (M26/T26.8).
    /// `Chip { text }` was the spelling until this widget had a memo
    /// to keep; `Label` has had `new` since it had one.
    pub fn new(text: T) -> Self {
        Chip {
            text,
            selected: false,
            removable: false,
            on_click: None,
            on_remove: None,
            on_x: false,
            width: 0.0,
            pad_right: 0.0,
            measured: fulgurite::text::FoldedText::new(),
        }
    }

    /// Replace the text, and answer whether it changed.
    pub fn set(&mut self, text: T) -> bool {
        let changed = self.text.as_ref() != text.as_ref();
        self.text = text;
        changed
    }

    fn extra(&self) -> f32 {
        if self.removable { Self::REMOVE_W } else { 0.0 }
    }
}

impl<T: TextStorage, S: 'static> Widget for Chip<T, S> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];

    const KIND: &'static str = "chip";

    fn type_defaults() -> Style {
        Style {
            width: Length::Shrink,
            height: Length::Shrink,
            radius: 14.0,
            padding: Edges { left: 12.0, right: 12.0, top: 5.0, bottom: 5.0 },
            background: Color(0xe8, 0xed, 0xf7, 0xff),
            color: Color(0x30, 0x3a, 0x4c, 0xff),
            font_size: 13.0,
            font_weight: 500.0,
            // A control: it answers the pointer (M57/B2).
            pressed_dim: 0.18,
            hover_dim: 0.08,
            cursor: fulgurite::style::Cursor::Pointer,
            ..Style::default()
        }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::PADDING,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::CURSOR,
            fulgurite::style::Fields::FOCUS_RING,
            fulgurite::style::Fields::PRESSED_DIM,
            fulgurite::style::Fields::HOVER_DIM,
            fulgurite::style::Fields::TRANSITION,
            fulgurite::style::Fields::COLOR,
            fulgurite::style::Fields::BACKGROUND,
            fulgurite::style::Fields::BORDER,
            fulgurite::style::Fields::BACKGROUND_FILL,
            fulgurite::style::Fields::RADIUS,
            fulgurite::style::Fields::FONT_SIZE,
            fulgurite::style::Fields::FONT_WEIGHT,
        ]))// **`Track`, not `Surface`** (M57/B2): a chip sits *on* a surface —
        // a card, a panel — so a surface body is invisible exactly where
        // chips are used; the showcase's stage showed three bare words.
        .with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text).background(fulgurite::style::Role::Track))];
}

impl<T: TextStorage, S: 'static> Node for Chip<T, S> {
    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        let text = self.text.as_ref();
        // In the offer less the padding and the ×'s column, where it is
        // painted (R-h-widgets-4, `Toast`'s sibling). Keyed on that room,
        // so a chip made removable after its first layout re-measures.
        let room = (crate::ops::text_room(limits, &me) - self.extra()).max(0.0);
        let key = fulgurite::text::MeasureKey::new(cx, room, limits.max_h, &me);
        let m = self.measured.get_or(key, text, || {
            cx.text.measure_weighted(text, me.font_size, me.font_weight, room)
        });
        let content = Size { w: m.w + me.padding.horizontal() + self.extra(), h: m.h + me.padding.vertical() };
        let size = resolve_self(limits, &me, content);
        self.width = size.w;
        self.pad_right = me.padding.right;
        record_painted(st, i, limits, size, &me)
    }

    /// `:checked` or `:unchecked` for a chip that can be on — one with
    /// `on_click`, or one `selected` — and nothing for a static one
    /// (M62/T62.7b): exactly when `observe` publishes `toggled`, from this.
    fn style_state(&self) -> fulgurite::style::StateSet {
        if self.on_click.is_some() || self.selected {
            fulgurite::style::StateSet::checked(self.selected)
        } else {
            fulgurite::style::StateSet::NONE
        }
    }

    fulgurite::a11y_items! {
    /// What a screen reader and the agent are told — M57/A17
    /// (`docs/plan-widget-fixes.md`). This published nothing at all
    /// (`GenericContainer`, no value) until M57.
    ///
    /// **A button, named by its text** — M91, R-l-14. A chip is a
    /// focusable control (a static tag is a [`Badge`]), and it published
    /// `Label` with a value and no action, so a reader announced a filter
    /// as text it could not press. With `on_click` it publishes `Click`,
    /// which the pass's activation routes to `on_click` as Enter does;
    /// with `on_click` or `selected` it reports `toggled`, a toggle
    /// button's pressed state, so a filter chip says whether it is on.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        use fulgurite::observe::accesskit as ak;
        node.set_role(ak::Role::Button);
        node.set_label(self.text.as_ref());
        if self.on_click.is_some() {
            node.add_action(ak::Action::Click);
        }
        // From `style_state` (M62/T62.7b): `toggled` and `:checked` are one
        // answer.
        fulgurite::observe::publish_style_state(node, self.style_state());
    }
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = rect_of(s);
        if r[2] <= r[0] || r[3] <= r[1] {
            return;
        }
        let radius = s.radius.min((r[3] - r[1]) / 2.0);
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, radius);
        fulgurite::ops::border(st, i, out);
        // Selected: a tint and an outline in the text colour, so the
        // state reads on any ground without a new palette role.
        if self.selected {
            let c = s.fg;
            out.rounded_rect(r, Color(c.0, c.1, c.2, 0x24), radius);
            out.stroked_rect(r, c, radius, 1.5);
        }
        // The text centred on the measure, in the space left of the ×.
        let m = self.measured.size();
        let room = (r[2] - r[0]) - self.extra();
        let x = r[0] + (room - m.w).max(0.0) / 2.0;
        let y = r[1] + ((r[3] - r[1]) - m.h).max(0.0) / 2.0;
        out.text_weighted([x, y, x + m.w, y + m.h], self.text.as_ref(), s.font_size, s.font_weight, s.fg);
        if self.removable {
            // Two strokes, 8 px, centred in the × column.
            let cx = r[2] - s.pad.2 - Self::REMOVE_W / 2.0 + 2.0;
            let cy = (r[1] + r[3]) / 2.0;
            let d = 4.0;
            out.line(Point { x: cx - d, y: cy - d }, Point { x: cx + d, y: cy + d }, 1.5, s.fg);
            out.line(Point { x: cx - d, y: cy + d }, Point { x: cx + d, y: cy - d }, 1.5, s.fg);
        }
    }

    fn on_event(&mut self, ev: &Event, cx: &fulgurite::EventCtx) -> bool {
        // Which part the gesture is on, for the handler pass 2 asks for.
        // A press and its release must both be on the × — a press that
        // slides off it and lets go on the body is a click, not a remove.
        // The × column as `paint` draws it: inside the right padding.
        let over = self.removable && cx.local.x >= self.width - self.pad_right - self.extra();
        match ev {
            Event::PointerDown { .. } => self.on_x = over,
            // pointer-cancel: `on_x` is read only when a click activates,
            // and an activation needs a press on the chip, which sets it
            // afresh (M96/T96.4).
            Event::PointerUp { .. } => self.on_x &= over,
            Event::Key { .. } => self.on_x = false,
            _ => {}
        }
        false
    }

    fulgurite::leaf_common!(Chip<T, S>, NodeDesc::FOCUSABLE);
}

/// A round token carrying initials.
///
/// **Initials, not an image**, and deliberately: an avatar that took an
/// [`fulgurite::ImageId`] would be an `Image` with a radius, which
/// the core already has. What this adds is the *fallback* every avatar
/// needs anyway — the two letters shown while the picture is missing,
/// loading, or was never set.
pub struct Avatar<S: TextStorage = &'static str> {
    /// Up to two characters. Longer is trimmed rather than refused: an
    /// avatar is decoration, and a panic here would take a frame down
    /// over a name.
    pub initials: S,
    /// The shown initials' measured box, so `paint` can centre them —
    /// M57/B3. Keyed on a fold of the bytes, as `Badge`'s is.
    measured: fulgurite::text::FoldedText,
}

impl<S: TextStorage> Default for Avatar<S> {
    fn default() -> Self {
        Avatar { initials: S::default(), measured: fulgurite::text::FoldedText::new() }
    }
}

impl<S: TextStorage> Avatar<S> {
    /// A constructor, because the memo is private (M57/B3) — the same
    /// reason `Badge::new` exists.
    pub fn new(initials: S) -> Self {
        Avatar { initials, measured: fulgurite::text::FoldedText::new() }
    }

    /// Replace the initials, and answer whether they changed.
    pub fn set(&mut self, initials: S) -> bool {
        let changed = self.initials.as_ref() != initials.as_ref();
        self.initials = initials;
        changed
    }

    /// The first two `char`s — **not bytes**, or a two-letter initial
    /// from any alphabet with multi-byte letters would slice a character
    /// in half and panic on the way to a `&str`.
    fn shown(&self) -> &str {
        let s = self.initials.as_ref();
        match s.char_indices().nth(2) {
            Some((at, _)) => &s[..at],
            None => s,
        }
    }
}

impl<S: TextStorage> Widget for Avatar<S> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    /// Rigid: an avatar is a fixed circle whatever is in it.
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = LEAF;

    const KIND: &'static str = "avatar";

    fn type_defaults() -> Style {
        Style {
            width: Length::Fixed(AVATAR),
            height: Length::Fixed(AVATAR),
            radius: AVATAR / 2.0,
            background: Color(0x5b, 0x6b, 0x8c, 0xff),
            color: Color(0xff, 0xff, 0xff, 0xff),
            font_size: 15.0,
            font_weight: 700.0,
            ..Style::default()
        }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
            fulgurite::style::Fields::BACKGROUND,
            fulgurite::style::Fields::BORDER,
            fulgurite::style::Fields::BACKGROUND_FILL,
            fulgurite::style::Fields::FONT_SIZE,
            fulgurite::style::Fields::FONT_WEIGHT,
        ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Page).background(fulgurite::style::Role::Muted))];
}

const AVATAR: f32 = 40.0;

impl<S: TextStorage> Node for Avatar<S> {
    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        let size = resolve_self(limits, &me, Size { w: AVATAR, h: AVATAR });
        // Measured so paint can centre them (M57/B3).
        let key = fulgurite::text::MeasureKey::new(cx, f32::INFINITY, limits.max_h, &me);
        let s = self.initials.as_ref();
        let shown = match s.char_indices().nth(2) {
            Some((at, _)) => &s[..at],
            None => s,
        };
        self.measured.get_or(key, shown, || cx.text.measure_weighted(shown, me.font_size, me.font_weight, f32::INFINITY));
        record_painted(st, i, limits, size, &me)
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let s = &st[i];
        let r = rect_of(s);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        fulgurite::ops::fill(st, i, out);
        out.rounded_rect(r, s.bg, w.min(h) / 2.0);
        fulgurite::ops::border(st, i, out);
        // **Centred on the measured initials** — M57/B3. This passed the
        // whole avatar to the text primitive on the belief that it aligns
        // within its box; it draws from the box's left edge, so the
        // initials sat 9.5–14 px left of centre and a "J" poked out of the
        // circle (`docs/widget-audit.md`, bug 2). Clipped to the avatar,
        // so a wide pair cannot spill.
        let m = self.measured.size();
        let x = r[0] + (w - m.w) / 2.0;
        let y = r[1] + (h - m.h) / 2.0;
        out.push_clip(r);
        out.text_weighted([x, y, x + m.w, y + m.h], self.shown(), s.font_size, s.font_weight, s.fg);
        out.pop_clip();
    }

    fulgurite::a11y_items! {
    /// An image, labelled by its initials — M48/T48.6.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::Image);
        node.set_label(self.initials.as_ref());
    }
    }

    fulgurite::leaf_common!(Avatar<S>, 0, nohit);
}

/// Which mark an [`Icon`] draws.
///
/// **A closed enum, not a font codepoint**, and that is the decision
/// worth recording. A glyph-based icon set needs the icon font present
/// and correct at every scale factor on every platform, and the failure
/// mode when it is not is the missing-glyph box — which is exactly how
/// `examples/glasswall` lost twenty-two of its twenty-four icons. These
/// are drawn from primitives the renderer already has, so they cannot go
/// missing and they scale with the box.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Symbol {
    /// A right-pointing triangle.
    #[default]
    Play,
    /// Two vertical bars.
    Pause,
    /// A filled square.
    Stop,
    /// A tick.
    Check,
    /// A cross.
    Close,
    /// A chevron, pointing down.
    Down,
    /// A plus.
    Plus,
    /// A minus.
    Minus,
    /// A magnifier: a ring and a handle — M27/T27.5, for `SearchField`.
    ///
    /// Drawn from primitives like every other symbol here. A glyph would
    /// need the icon font present and correct at every scale on every
    /// platform, and the failure mode when it is not is the
    /// missing-glyph box — which is how `examples/glasswall` lost
    /// twenty-two of its twenty-four icons.
    Search,
}

/// A small mark drawn from primitives — see [`Symbol`].
#[derive(Default)]
pub struct Icon {
    pub symbol: Symbol,
}

impl Icon {
    pub fn new(symbol: Symbol) -> Self {
        Icon { symbol }
    }
}

impl Widget for Icon {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = LEAF;

    const KIND: &'static str = "icon";

    fn type_defaults() -> Style {
        Style {
            width: Length::Fixed(ICON),
            height: Length::Fixed(ICON),
            color: Color(0x30, 0x3a, 0x4c, 0xff),
            ..Style::default()
        }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
        ])).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text))];
}

const ICON: f32 = 20.0;

impl Node for Icon {
    fn layout(
        &mut self,
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        let size = resolve_self(limits, &me, Size { w: ICON, h: ICON });
        record_painted(st, i, limits, size, &me)
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        use fulgurite::Point;
        let s = &st[i];
        let r = rect_of(s);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        // Everything is expressed in the box's own units, so an icon is
        // the same mark at 12 px and at 96.
        let d = w.min(h);
        let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
        let k = d * 0.30;
        let stroke = (d * 0.12).max(1.0);
        let c = s.fg;
        let at = |x: f32, y: f32| Point { x: cx + x, y: cy + y };
        match self.symbol {
            // A triangle as **horizontal** runs, half a logical pixel
            // tall: the renderer has no polygon. It was vertical `Line`s
            // whose widths were fractions of a pixel, and snapping them
            // to the grid (M57/A15) left alternate columns empty — a
            // striped mark (M57/B4). Rows that share an edge snap to the
            // same pixel, so they tile with no gap and no overlap at any
            // scale; a row that snaps to nothing is covered by the next.
            Symbol::Play => {
                let (x0, len) = (cx - k * 0.7, k * 1.4);
                let rows = fulgurite::num::ceil(k * 4.0).max(2.0) as i32;
                let dy = 2.0 * k / rows as f32;
                for n in 0..rows {
                    let y = cy - k + n as f32 * dy;
                    // The width at the row's centre: full at the middle,
                    // nothing at the two corners.
                    let t = 1.0 - ((y + dy / 2.0) - cy).abs() / k;
                    out.rect([x0, y, x0 + len * t, y + dy], c);
                }
            }
            Symbol::Pause => {
                let bw = k * 0.42;
                out.rect([cx - k * 0.62, cy - k, cx - k * 0.62 + bw, cy + k], c);
                out.rect([cx + k * 0.20, cy - k, cx + k * 0.20 + bw, cy + k], c);
            }
            Symbol::Stop => out.rect([cx - k, cy - k, cx + k, cy + k], c),
            Symbol::Check => {
                out.line(at(-k, 0.0), at(-k * 0.25, k * 0.7), stroke, c);
                out.line(at(-k * 0.25, k * 0.7), at(k, -k * 0.75), stroke, c);
            }
            Symbol::Close => {
                out.line(at(-k, -k), at(k, k), stroke, c);
                out.line(at(-k, k), at(k, -k), stroke, c);
            }
            Symbol::Down => {
                out.line(at(-k, -k * 0.4), at(0.0, k * 0.45), stroke, c);
                out.line(at(0.0, k * 0.45), at(k, -k * 0.4), stroke, c);
            }
            Symbol::Plus => {
                out.line(at(-k, 0.0), at(k, 0.0), stroke, c);
                out.line(at(0.0, -k), at(0.0, k), stroke, c);
            }
            Symbol::Minus => out.line(at(-k, 0.0), at(k, 0.0), stroke, c),
            Symbol::Search => {
                // A hollow ring plus a handle. Chords off
                // `chart::unit`'s quarter-turn table, for the reason that
                // table exists: **no trig in a `no_std` crate that has
                // needed none**, and `Spinner`'s ring is drawn the same
                // way. `Cmd` has no stroked ellipse either — only the
                // inset stroked *rect* M27/T27.1 added, which cannot
                // round to a circle this small without reading as a blob.
                //
                // The ring is offset up and left so the handle has room
                // inside the icon's own box rather than overhanging it.
                //
                // A thinner stroke and a wider ring than the other marks
                // (M57/B4): at the shared 0.12 d stroke a 24 px icon's
                // ring had a hole under 2 px and read as a filled dot.
                let (ox, oy) = (-k * 0.16, -k * 0.16);
                let r = k * 0.68;
                let stroke = (d * 0.085).max(1.0);
                let n = 16;
                let ring = |seg: usize| {
                    let u = crate::chart::unit(seg * (crate::chart::STEPS_ROUND / n));
                    at(ox + u.0 * r, oy + u.1 * r)
                };
                for seg in 0..n {
                    out.line(ring(seg), ring((seg + 1) % n), stroke, c);
                }
                // The handle, from the ring's lower-right corner out to
                // the icon's own.
                let d = core::f32::consts::FRAC_1_SQRT_2;
                out.line(at(ox + r * d, oy + r * d), at(k * 0.92, k * 0.92), stroke, c);
            }
        }
    }

    fulgurite::a11y_items! {
    /// An image, labelled by its symbol's name — M48/T48.6. The review
    /// listed eight widgets with no `observe`; the coverage walk found this
    /// ninth.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::Image);
        node.set_label(fulgurite::observe::alloc::format!("{:?}", self.symbol));
    }
    }

    fulgurite::leaf_common!(Icon, 0, nohit);
}

/// **No handlers.** Every widget in a tree must answer `Handlers`, and a
/// widget that carries no `on_*` field answers `None` — dispatch then
/// walks past it. This is one impl per type rather than a blanket one
/// because a blanket `impl<W, S> Handlers<S> for W` would collide with
/// every widget that *does* have handlers.
impl<S> fulgurite::event::Handlers<S> for Divider {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        None
    }
}

/// **No handlers.** Every widget in a tree must answer `Handlers`, and a
/// widget that carries no `on_*` field answers `None` — dispatch then
/// walks past it. This is one impl per type rather than a blanket one
/// because a blanket `impl<W, S> Handlers<S> for W` would collide with
/// every widget that *does* have handlers.
impl<S, T: TextStorage> fulgurite::event::Handlers<S> for Badge<T> {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        None
    }
}

/// **No handlers.** Every widget in a tree must answer `Handlers`, and a
/// widget that carries no `on_*` field answers `None` — dispatch then
/// walks past it. This is one impl per type rather than a blanket one
/// because a blanket `impl<W, S> Handlers<S> for W` would collide with
/// every widget that *does* have handlers.
impl<S: 'static, T: TextStorage> fulgurite::event::Handlers<S> for Chip<T, S> {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        if self.on_x { self.on_remove } else { self.on_click }
    }
}

/// **No handlers.** Every widget in a tree must answer `Handlers`, and a
/// widget that carries no `on_*` field answers `None` — dispatch then
/// walks past it. This is one impl per type rather than a blanket one
/// because a blanket `impl<W, S> Handlers<S> for W` would collide with
/// every widget that *does* have handlers.
impl<S, T: TextStorage> fulgurite::event::Handlers<S> for Avatar<T> {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        None
    }
}

/// **No handlers.** Every widget in a tree must answer `Handlers`, and a
/// widget that carries no `on_*` field answers `None` — dispatch then
/// walks past it. This is one impl per type rather than a blanket one
/// because a blanket `impl<W, S> Handlers<S> for W` would collide with
/// every widget that *does* have handlers.
impl<S> fulgurite::event::Handlers<S> for Icon {
    fn handler(
        &self,
        _sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        None
    }
}
