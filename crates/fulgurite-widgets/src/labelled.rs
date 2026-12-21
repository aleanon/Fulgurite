//! A control with its label: a press on the words is a press on the
//! control — M57/B11 (`docs/plan-widget-fixes.md`).
//!
//! # Why a wrapper, and why the hit goes to the control
//!
//! The showcase put a `Label` beside each checkbox, switch and radio in a
//! row, and clicking "I agree" did nothing: the label was a separate node
//! with no handler, so the press stopped at the row
//! (`docs/widget-audit.md`, CheckBox). Every desktop toolkit makes a
//! control's label part of its target.
//!
//! `Labelled<W>` paints the text beside any control, and its
//! [`Node::hit`] answers a point on the label **with the control's own
//! node**. That one decision is the whole feature: the pass then hovers,
//! presses, focuses and activates the control exactly as if it had been
//! hit directly — its hover shade, its press shade, the release rule that
//! a click must begin and end on it (M57/A9) — with no second path to keep
//! in step. The control's type is unchanged, so a `Toggle` keeps its own
//! `on` and handler.
//!
//! **For a control that reads where it was pressed, a label press is a
//! press past its edge.** The hit carries the point in the *control's*
//! coordinates, and the label sits after the control, so its local x is
//! beyond the control's width. A toggle does not read the point; a
//! `Slider` does, and a `Labelled<Slider>` set to 0.25 goes to 1.0 when
//! its label is pressed (M91, R-widgets-other-7). Labelling such a
//! control is not supported: the press is not mapped to the control's
//! centre (D8, `docs/plan-review-fixes-26ff183.md` §4).
//!
//! The label's text is `Role::Text` through the seed, at the kind's font
//! size, and it takes no events of its own.

use fulgurite::desc::{Constraints, NodeDesc, NodeState, Point, Size, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::style::{Fields, Length, Seed, Style};
use fulgurite::widget::{Node, Widget};
use fulgurite::LayoutCx;

/// Upper bound on `1 + W::NODE_COUNT`, for the same reason as
/// [`crate::surface::MAX_SURFACE_NODES`].
pub const MAX_LABELLED_NODES: usize = 64;

/// The control's part id: `#owner > #labelled-control` addresses it.
pub const PART_CONTROL: &str = "labelled-control";

/// A control and the words that name it.
///
/// **The words are any `T: AsRef<str>`** (M104/T104.10, #17's sibling):
/// `&'static str` by default, so a label written in the source costs what
/// it did, and a `Labelled<W, String>` takes one built at run time. Written
/// through the public field either way; the measure memo keys on the text's
/// content, so a changed label is measured at the next layout.
pub struct Labelled<W: Widget, T: AsRef<str> = &'static str> {
    pub control: W,
    /// What it says. Beside the control, after it.
    pub label: T,
    measured: fulgurite::text::FoldedText,
    /// The spacing the last layout put between control and label: none
    /// when there is no label.
    gap: f32,
}

impl<W: Widget + Default, T: AsRef<str> + Default> Default for Labelled<W, T> {
    fn default() -> Self {
        Labelled::new(W::default(), T::default())
    }
}

impl<W: Widget, T: AsRef<str>> Labelled<W, T> {
    /// The control's index, relative to this node.
    const AT: usize = 1;

    pub fn new(control: W, label: T) -> Self {
        Labelled { control, label, measured: fulgurite::text::FoldedText::new(), gap: 0.0 }
    }
}

pub struct LabelledTable<W>(core::marker::PhantomData<W>);

/// The tables as this wrapper builds them, padded; [`fulgurite::widget::Fitted`]
/// is what it publishes (M92/T92.91).
impl<W: Widget> fulgurite::widget::Padded for LabelledTable<W> {
    const NODES: &'static [NodeDesc] = Self::ARRAY.split_at(1 + W::NODE_COUNT).0;
    const SEEDS: &'static [Seed] = Self::SEED_ARRAY.split_at(1 + W::NODE_COUNT).0;
}

impl<W: Widget> LabelledTable<W> {
    const ARRAY: [NodeDesc; MAX_LABELLED_NODES] = {
        assert!(W::NODE_COUNT < MAX_LABELLED_NODES, "Labelled control exceeds MAX_LABELLED_NODES");
        let mut t = [NodeDesc::EMPTY; MAX_LABELLED_NODES];
        t[0] = NodeDesc::new(1, NO_PARENT, 0, 1, NodeDesc::CONTAINER);
        fulgurite::widget::splice_child(&mut t, 1, W::SUB_TABLE, 0);
        // The control is a part with a name, so a selector can reach it
        // past the wrapper: `#my_toggle > #labelled-control`.
        t[1] = t[1].with_id(PART_CONTROL);
        t
    };
    pub const SLICE: &'static [NodeDesc] = fulgurite::widget::Fitted::<Self>::NODES;

    const SEED_ARRAY: [Seed; MAX_LABELLED_NODES] = {
        let mut s = [Seed::WIDGET; MAX_LABELLED_NODES];
        s[0] = Seed::new(
            <Labelled<W> as Widget>::KIND,
            <Labelled<W> as Widget>::type_defaults,
            Fields::of(&[
                Fields::WIDTH,
                Fields::HEIGHT,
                Fields::SPACING,
                Fields::COLOR,
                Fields::FONT_SIZE,
                Fields::FONT_WEIGHT,
                // No `CURSOR` (M94/T94.12, R-h-close-4): a hit on the words
                // is answered as the control's, so the host shows the
                // control's cursor there and never this node's; measured
                // by `tests/style_reads.rs`.
                Fields::VISIBLE,
            ]),
        )
        .with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text));
        fulgurite::widget::splice_seeds(&mut s, 1, W::SEEDS);
        s
    };
    pub const SEED_SLICE: &'static [Seed] = fulgurite::widget::Fitted::<Self>::SEEDS;
}

impl<W: Widget, T: AsRef<str>> Widget for Labelled<W, T> {
    const NODE_COUNT: usize = 1 + W::NODE_COUNT;
    const DEPTH: usize = 1 + W::DEPTH;
    const STACK: usize = ::fulgurite::desc::WRAPPER_STACK_BYTES + W::STACK;
    /// Its width follows its text.
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = LabelledTable::<W>::SLICE;
    const KIND: &'static str = "labelled";
    /// Every spliced child's, so a row template's names reach
    /// `include_lss!` through this widget (M91/T91.42).
    const ARENA_NAMES: fulgurite::widget::ArenaNames =
        fulgurite::widget::ArenaNames::union(&[<W as Widget>::ARENA_NAMES]);
    const SEEDS: &'static [Seed] = LabelledTable::<W>::SEED_SLICE;

    fn type_defaults() -> Style {
        Style {
            width: Length::Shrink,
            height: Length::Shrink,
            spacing: 10.0,
            color: Color(0x1b, 0x22, 0x30, 0xff),
            font_size: 14.0,
            // The words are part of the target, and say so with the
            // control's cursor: `hit` answers the words as the control.
            ..Style::default()
        }
    }
}

impl<W: Widget, T: AsRef<str>> Labelled<W, T> {
    /// The label's rect, from the laid-out control.
    fn label_rect(&self, st: &[NodeState], i: usize) -> [f32; 4] {
        let me = &st[i];
        let c = &st[i + Self::AT];
        let m = self.measured.size();
        let x = c.pos.x + c.size.w + self.gap;
        let y = me.pos.y + (me.size.h - m.h).max(0.0) / 2.0;
        [x, y, x + m.w, y + m.h]
    }
}

impl<W: Widget, T: AsRef<str>> Node for Labelled<W, T> {
    fulgurite::node_count!();
    fn kind_name(&self) -> &'static str {
        <Self as Widget>::KIND
    }

    fn defaults(&self) -> Style {
        <Self as Widget>::type_defaults()
    }

    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let me = style[i];
        if !me.visible {
            return fulgurite::ops::hide_subtree(st, i, limits, Self::NODE_COUNT);
        }
        // The control at its own size: its minimum is not inherited
        // (M27/T27.5's rule for a wrapper). **Inside this node's own box**
        // (M96/T96.2, R-j-text-1, M57/B26's rule): it was offered `limits`,
        // so a `Fixed(200)` `Labelled` in a 400 px column laid a filling
        // control out 400 wide and drew its label past its own edge.
        let own = fulgurite::ops::within_own_size(limits, &me);
        let loose = Constraints { min_w: 0.0, min_h: 0.0, ..own };
        let c = self.control.layout(cx, loose, style, st, i + Self::AT);
        let text = self.label.as_ref();
        let room = (own.max_w - c.w - me.spacing).max(0.0);
        // Keyed on the room it measures in, which moves with the control's
        // width under the same limits (M92/T92.60).
        let key = fulgurite::text::MeasureKey::new(cx, room, own.max_h, &me);
        let m = self.measured.get_or(key, text, || cx.text.measure_weighted(text, me.font_size, me.font_weight, room));
        self.gap = if text.is_empty() { 0.0 } else { me.spacing };
        let content = Size { w: c.w + self.gap + if text.is_empty() { 0.0 } else { m.w }, h: c.h.max(m.h) };
        let s = fulgurite::ops::resolve_self(limits, &me, content);
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fn place(&mut self, origin: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = origin;
        let ch = st[i + Self::AT].size.h;
        let dy = (st[i].size.h - ch).max(0.0) / 2.0;
        self.control.place(Point { x: origin.x, y: origin.y + dy }, style, st, i + Self::AT);
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        if st[i].size.w <= 0.0 || st[i].size.h <= 0.0 {
            return;
        }
        fulgurite::ops::paint_child(&self.control, st, i + Self::AT, out);
        if !self.label.as_ref().is_empty() {
            let s = &st[i];
            out.text_weighted(self.label_rect(st, i), self.label.as_ref(), s.font_size, s.font_weight, s.fg);
        }
    }

    /// **A point on the label is a point on the control.** See the module
    /// docs: every consequence of a press follows from answering with the
    /// control's node, so nothing else here handles events. The local
    /// point is the label's, in the control's coordinates, so it lies
    /// past the control's right edge; a control that reads it (a slider)
    /// is not one to label this way.
    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<fulgurite::Hit> {
        if !fulgurite::hit::contains(&st[i], x, y) {
            return None;
        }
        if let Some(h) = self.control.hit(st, i + Self::AT, x, y) {
            return Some(h);
        }
        let c = i + Self::AT;
        Some(fulgurite::Hit {
            node: c as u32,
            inner: None,
            local: Point { x: x - st[c].pos.x, y: y - st[c].pos.y },
        })
    }

    fn node(&self, k: usize) -> &dyn Node {
        if k == 0 { self } else { self.control.node(k - Self::AT) }
    }

    fn node_mut(&mut self, k: usize) -> &mut dyn Node {
        if k == 0 { self } else { self.control.node_mut(k - Self::AT) }
    }

    fulgurite::a11y_items! {
    /// The words, published as what they are: a reader and the agent's
    /// `~text` selector find the control by them.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::Label);
        node.set_value(self.label.as_ref());
    }
    }
}

impl<W, S, T> fulgurite::event::Handlers<S> for Labelled<W, T>
where
    W: Widget + fulgurite::event::Handlers<S>,
    T: AsRef<str>,
{
    fn handler(
        &self,
        sel: fulgurite::event::NodeSel,
    ) -> Option<fn(&mut S, &fulgurite::event::EventCtx)> {
        if sel.i == 0 {
            return None;
        }
        self.control.handler(fulgurite::event::NodeSel { i: sel.i - Self::AT, inner: sel.inner })
    }
}
