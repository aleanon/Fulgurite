//! `Select<S, D>` — a dropdown: a trigger, and a popup list of options.
//!
//! This is **T11.5**, deferred on 2026-09-04 because it needed a layout
//! capability the model did not have, and unblocked in three separate
//! milestones that were not framed as paying that debt:
//!
//! | prerequisite | landed |
//! |---|---|
//! | paint order versus tree order | M15/T15.0 — the overlay phase, [`fulgurite::Painter::defer`] |
//! | dismissal on click-outside | M15/T15.1 — `pass::dispatch_overlaid` |
//! | a stack/absolute layout mode | M17/T11.6 — `#[widget(stack)]` |
//!
//! So what is left is widget code, and most of *that* is already
//! written: [`crate::popup::Popup`] is the out-of-flow half and
//! [`fulgurite::repeat::Repeat`] is the rows.
//!
//! # The option count is data
//!
//! `Repeat`, not a field per option — which matters more here than it
//! looks. A menu's length is a property of what the application is
//! showing, not of the tree's *shape*, and a static tree is very willing
//! to confuse the two: `examples/showcase` wrote eighteen `Row` fields,
//! eighteen `pick0..pick17` handlers and a `[&mut Row; 18]` rebind,
//! ~160 lines whose only content was the number eighteen. A `Repeat` is
//! four nodes whatever the count, and one handler serves every row
//! because [`fulgurite::EventCtx::row`] says which was hit — recomputed by
//! hit testing each frame, so it cannot go stale the way a captured
//! index can.
//!
//! # It is controlled — the application owns `open` (M33/T33.3)
//!
//! Following `Toggle`'s precedent, which never flips itself: whether the
//! menu is open is the **application's** state, bound into the popup with
//! the value form, `#[bind(ui.picker.menu.open, open)]`.
//!
//! - **Opening** is the trigger's `on_click` (it is a [`Button`]): the
//!   application sets its `open`.
//! - **Choosing** is a row's `on_click`, with `ctx.row` set: the
//!   application records the choice and clears `open`.
//! - **Dismissal** — Escape, or a press outside every overlay — is done by
//!   `pass::dispatch_overlaid`, which then asks the popup's owner for its
//!   [`Select::on_dismiss`] and runs it, so the application can clear
//!   `open`. Without that call the state would still say "open" and the
//!   next binding would reopen the menu.
//!
//! - **The keyboard** (M44/T44.10): Enter on the trigger opens it as a
//!   click does; the menu then takes focus — its list is this widget's
//!   one focusable part besides the trigger, and a Tab stop only while
//!   open — Up, Down, Home, End and the page keys move the list's
//!   active row, and Enter or Space runs that row's `on_click` with
//!   `ctx.row` set, exactly as a click on it would. Escape, Tab and a
//!   choice all return focus to the trigger.
//!
//! Until M33 the widget owned opening (a press on the trigger, in
//! `on_event`) and the application closed it by reaching into the tree —
//! which a split application, whose handlers cannot reach the tree,
//! cannot do. Pressing the trigger while the menu is open still closes it
//! and leaves it closed: the press is dismissed and consumed, and so is
//! its release (`InputState::swallow_release`), so the trigger's
//! `on_click` never runs.

use fulgurite::cx::LayoutCx;
use fulgurite::desc::{Constraints, NodeDesc, NodeState, Point, Size, NO_PARENT};
use fulgurite::display::Painter;
use fulgurite::event::{Event, EventCtx, Key};
use fulgurite::hit::Hit;
use crate::ops::Button;
use crate::popup::{Anchor, Popup};
use fulgurite::repeat::Repeat;
use fulgurite::style::{Seed, Style};
use fulgurite::widget::{Node, Widget};

/// One row of the menu. A `Button`, so a row gets hover, press and focus
/// from the core rather than from this file.
///
/// Its own kind, `selectrow` (M57/C1), so a row's look is the widget's and
/// a sheet can restyle rows without reaching every other button.
pub type Row<S> = Button<S, alloc::string::String, true>;

/// The closed control: an ordinary button, which is what it looks like.
pub type Trigger<S> = Button<S, alloc::string::String>;

/// The menu itself: rows in an out-of-flow popup.
///
/// **Named `Menu` until M27/T27.2.** The wider name is wanted for the
/// nested command menu M27 builds, and the narrower one was the more
/// accurate of the two anyway: this is the menu *of a `Select`*, not a
/// menu in general. Renaming the alias rather than the widget is the
/// cheaper half — seven uses, all in this file.
///
/// The collision was never a compile error, since the two would live in
/// different crates and neither is in the prelude. What it costs is
/// prose: `check_doc_identifiers.sh` says of itself that it "does not
/// know scope", so a backticked `Menu` in a doc comment would pass
/// whichever one the writer meant, forever. `Rule` *was* a hard
/// collision — it is in the prelude, so a `Rule` widget makes a glob
/// import ambiguous — which is why tranche 1 shipped `Divider`.
pub type SelectMenu<S, D> = Popup<Repeat<Row<S>, D>>;

/// A dropdown.
///
/// See the module docs for what it owns and what the application does.
pub struct Select<S: 'static, D: 'static> {
    /// What the closed control shows. The application writes the label.
    pub trigger: Trigger<S>,
    /// The rows, and whether they are showing. `menu.open` is what the
    /// application binds.
    pub menu: SelectMenu<S, D>,
    /// Run when the pass dismisses the menu — Escape, or a press outside
    /// it — so the application can clear its `open`. See the module docs.
    /// `None` until wired (the crate's convention, [`crate::ops::Button`]);
    /// a select nobody wired stays open once opened, and is `W1014`.
    pub on_dismiss: Option<fn(&mut S, &EventCtx)>,
    /// What a screen reader announces the control as — M54/T54.3. The
    /// trigger shows the chosen option; this says what is being chosen.
    /// Empty by default, and not published when empty. Only with `a11y`;
    /// write it through `set_label`, which every build has.
    label: fulgurite::widget::SpokenName,
    /// **The current choice, for the menu to mark** — M57/B21. Controlled,
    /// like the trigger's label: the application writes it. The reopened
    /// menu marked nothing (`docs/widget-audit.md`, Select).
    pub current: Option<usize>,
    /// The keyboard's row while the menu is open (M57/B21).
    highlight: Option<usize>,
    /// Whether the menu was open at the last layout, so the layout that
    /// opens it can scroll to `current` — M95/T95.9 (R-i-close-13).
    was_open: bool,
}

impl<S: 'static, D: 'static> Default for Select<S, D> {
    fn default() -> Self {
        let mut menu = SelectMenu::<S, D>::default();
        menu.anchor = Anchor::Below;
        Select { trigger: Trigger::<S>::default(), menu, on_dismiss: None, current: None, highlight: None, was_open: false,
            label: fulgurite::widget::SpokenName::NONE,
        }
    }
}

impl<S: 'static, D: 'static> Select<S, D> {
    /// A dropdown over `count` options, each `row_extent` px tall.
    ///
    /// `bind` configures a recycled row: its label **and** its
    /// `on_click`, which is one `fn` for every row because `ctx.row`
    /// carries the index. It cannot capture — a plain `fn` pointer is
    /// what makes a hot reload able to re-supply it (`docs/step4-hot-reload.md`).
    pub fn new(count: usize, row_extent: f32, bind: fn(&mut Row<S>, usize, &D)) -> Self {
        let mut s = Select::default();
        s.menu.content = Repeat::new(count, row_extent, bind);
        s
    }

    /// How many options the menu lists.
    pub fn count(&self) -> usize {
        self.menu.content.count
    }

    /// Change the option count. The tree's shape does not move.
    pub fn set_count(&mut self, n: usize) {
        self.menu.content.count = n;
    }

    pub fn is_open(&self) -> bool {
        self.menu.open
    }

    /// Close the menu directly. A controlled `Select` is closed by its
    /// application's state through the binding; this is for a host that
    /// drives the widget without one (a test, the agent's fixtures).
    pub fn close(&mut self) {
        self.menu.open = false;
    }

    /// Open it directly — see [`Select::close`].
    pub fn open(&mut self) {
        self.menu.open = true;
    }

    /// Index of the trigger within this subtree, and of the menu.
    const TRIGGER: usize = 1;
    const MENU: usize = 1 + <Trigger<S> as Widget>::NODE_COUNT;
}

/// The merged table for one `Select`, built at compile time — the same
/// technique [`crate::popup::PopupTable`] uses.
pub struct SelectTable<S, D>(core::marker::PhantomData<(S, D)>);

/// The tables as this wrapper builds them, padded; [`fulgurite::widget::Fitted`]
/// is what it publishes (M92/T92.91).
impl<S: 'static, D: 'static> fulgurite::widget::Padded for SelectTable<S, D> {
    const NODES: &'static [NodeDesc] = Self::ARRAY.split_at(Self::N).0;
    const SEEDS: &'static [Seed] = Self::SEED_ARRAY.split_at(Self::N).0;
}

impl<S: 'static, D: 'static> SelectTable<S, D> {
    const N: usize = 1 + <Trigger<S> as Widget>::NODE_COUNT + <SelectMenu<S, D> as Widget>::NODE_COUNT;

    const ARRAY: [NodeDesc; MAX_SELECT_NODES] = {
        assert!(Self::N <= MAX_SELECT_NODES, "Select exceeds MAX_SELECT_NODES");
        let mut t = [NodeDesc::EMPTY; MAX_SELECT_NODES];
        t[0] = NodeDesc::new(1, NO_PARENT, 0, 2, NodeDesc::CONTAINER);
        fulgurite::widget::splice_child(&mut t, 1, <Trigger<S> as Widget>::SUB_TABLE, 0);
        let menu_at = 1 + <Trigger<S> as Widget>::NODE_COUNT;
        fulgurite::widget::splice_child(&mut t, menu_at, <SelectMenu<S, D> as Widget>::SUB_TABLE, 0);
        t[1].next_sibling = menu_at as u32;
        // **The parts are addressable.** A `Select` is three `Button`s
        // and a panel, so `Kind("button")` cannot tell the trigger from
        // a row and nothing else can reach inside a composite at all —
        // not a stylesheet, not the agent's `#id` selectors. The derive
        // gives a *field* an id; a widget that is more than one node has
        // to name its own, and these are the names.
        //
        // Namespaced, because an unqualified `trigger` would collide
        // with an application's own `#[widget_id("trigger")]` and style
        // both.
        t[1] = t[1].with_id(PART_TRIGGER);
        t[menu_at] = t[menu_at].with_id(PART_POPUP);
        t[menu_at + 1] = t[menu_at + 1].with_id(PART_MENU);
        // **The list takes focus** (M44/T44.10), so a keyboard can choose
        // a row: focus is a table index and the rows are an arena, so the
        // list is the Tab stop and keeps an active row. It is one only
        // while open — a closed popup has no area, which is what the
        // focus walk checks.
        t[menu_at + 1].flags |= NodeDesc::FOCUSABLE;
        t
    };
    pub const SLICE: &'static [NodeDesc] = fulgurite::widget::Fitted::<Self>::NODES;

    const SEED_ARRAY: [Seed; MAX_SELECT_NODES] = {
        let mut s = [Seed::WIDGET; MAX_SELECT_NODES];
        s[0] = Seed::new(<Select<S, D> as Widget>::KIND, <Select<S, D> as Widget>::type_defaults, fulgurite::style::Fields::of(&[fulgurite::style::Fields::VISIBLE]));
        fulgurite::widget::splice_seeds(&mut s, 1, <Trigger<S> as Widget>::SEEDS);
        fulgurite::widget::splice_seeds(
            &mut s,
            1 + <Trigger<S> as Widget>::NODE_COUNT,
            <SelectMenu<S, D> as Widget>::SEEDS,
        );
        s
    };
    pub const SEED_SLICE: &'static [Seed] = fulgurite::widget::Fitted::<Self>::SEEDS;
}

/// Upper bound on a `Select`'s node count.
pub const MAX_SELECT_NODES: usize = 8;

/// `#id` of the closed control — what a stylesheet and the agent address.
pub const PART_TRIGGER: &str = "select-trigger";
/// `#id` of the out-of-flow popup.
pub const PART_POPUP: &str = "select-popup";
/// `#id` of the row list — the panel a stylesheet gives a background,
/// a radius and a height to.
pub const PART_MENU: &str = "select-menu";

// stack series: the `alloc` tier, which `fwq` (the leaf tier) cannot build; and its parts are fixed types, so no nest of it exists.
impl<S: 'static, D: 'static> Widget for Select<S, D> {
    const NODE_COUNT: usize = 1 + <Trigger<S> as Widget>::NODE_COUNT + <SelectMenu<S, D> as Widget>::NODE_COUNT;
    const DEPTH: usize = 1 + {
        let a = <Trigger<S> as Widget>::DEPTH;
        let b = <SelectMenu<S, D> as Widget>::DEPTH;
        if a > b {
            a
        } else {
            b
        }
    };
    const STACK: usize = ::fulgurite::desc::WRAPPER_STACK_BYTES + {
        let a = <Trigger<S> as Widget>::STACK;
        let b = <SelectMenu<S, D> as Widget>::STACK;
        if a > b {
            a
        } else {
            b
        }
    };
    /// Its size is the trigger's, and the menu is out of flow — so a
    /// longer option list never resizes anything above it. That is the
    /// property `Popup` exists for, inherited.
    const IS_RIGID: bool = <Trigger<S> as Widget>::IS_RIGID;
    const SUB_TABLE: &'static [NodeDesc] = SelectTable::<S, D>::SLICE;

    const KIND: &'static str = "select";
    /// Every spliced child's, so a row template's names reach
    /// `include_lss!` through this widget (M91/T91.42).
    const ARENA_NAMES: fulgurite::widget::ArenaNames =
        fulgurite::widget::ArenaNames::union(&[<Trigger<S> as Widget>::ARENA_NAMES, <SelectMenu<S, D> as Widget>::ARENA_NAMES]);

    const SEEDS: &'static [Seed] = SelectTable::<S, D>::SEED_SLICE;
}

impl<S: 'static, D: 'static> Node for Select<S, D> {
    fulgurite::node_count!();

    fulgurite::observe_items! {
    /// Whether nothing clears the application's `open` when the pass
    /// dismisses the menu, for `W1014` (M92/T92.99).
    fn stats(&self, out: &mut fulgurite::desc::NodeStats) {
        out.unwired = self.on_dismiss.is_none().then_some("on_dismiss");
    }
    }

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
            return fulgurite::ops::hide_subtree(st, i, limits, <Self as Widget>::NODE_COUNT);
        }
        // The trigger is the whole of what is in flow.
        let size = self.trigger.layout(cx, limits, style, st, i + Self::TRIGGER);
        // The menu measures itself loosely and reports zero, so it
        // cannot widen or lengthen this control.
        // Flipping above clears the trigger (M57/A18).
        self.menu.above_by = size.h;
        // The current choice and the keyboard's row, for the menu to draw.
        if !self.menu.open {
            self.highlight = None;
        }
        self.menu.content.current = self.current;
        self.menu.content.highlight = self.highlight;
        self.menu.layout(cx, limits, style, st, i + Self::MENU);
        // **It opens on its current option** — M95/T95.9 (R-i-close-13),
        // R-i-widgets-4's rule for a `PickList`. The mark was drawn and
        // nothing scrolled to it, so a long menu opened at the top with
        // the choice off-screen. The viewport is known only once the menu
        // is laid out, and the repeater materializes its window from the
        // scroll, so the frame that opens it lays it out again when the
        // scroll moved: once per opening, never on a frame it stays open.
        let opening = self.menu.open && !self.was_open;
        self.was_open = self.menu.open;
        if let Some(c) = self.current.filter(|_| opening) {
            let view = st[i + Self::MENU + 1].size.h;
            if self.menu.content.scroll_into_view(c, view) {
                self.menu.layout(cx, limits, style, st, i + Self::MENU);
            }
        }
        fulgurite::ops::record_painted(st, i, limits, size, &me)
    }

    fn place(&mut self, at: Point, style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
        self.trigger.place(at, style, st, i + Self::TRIGGER);
        // **Below the trigger, not at the control's origin.** `Popup`
        // anchors on the position its parent gives it, so handing it
        // `at` would put the menu *over* the trigger.
        let under = Point { x: at.x, y: at.y + st[i + Self::TRIGGER].size.h };
        self.menu.place(under, style, st, i + Self::MENU);
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        fulgurite::ops::paint_child(&self.trigger, st, i + Self::TRIGGER, out);
        fulgurite::ops::paint_child(&self.menu, st, i + Self::MENU, out);
    }

    fn hit(&self, st: &[NodeState], i: usize, x: f32, y: f32) -> Option<Hit> {
        // The menu first: it is drawn over the trigger's neighbours and
        // must take their clicks. A closed popup answers `None`.
        self.menu
            .hit(st, i + Self::MENU, x, y)
            .or_else(|| self.trigger.hit(st, i + Self::TRIGGER, x, y))
    }

    /// **Down and Up walk the open menu** — M57/B21. The menu's rows are
    /// the application's and cannot take focus, so the keyboard stays on
    /// the trigger and moves a highlight; Enter on the trigger reaches the
    /// highlighted row through `activation_redirect`. Tab was trapped in
    /// the overlay and focus never reached a row, so a keyboard user could
    /// open a Select and not choose from it.
    fn on_event(&mut self, ev: &Event, _cx: &EventCtx) -> bool {
        match ev {
            Event::Key { key: k @ (Key::Down | Key::Up), down: true } if self.menu.open => {
                let d = if *k == Key::Down { 1 } else { -1 };
                let from = self.highlight.or(self.current);
                match crate::step_rows(self.menu.content.count, from, d, |_| true) {
                    Some(h) => {
                        self.highlight = Some(h);
                        true
                    }
                    None => false,
                }
            }
            _ => false,
        }
    }

    fn activation_redirect(&self, i: usize) -> Option<(u32, u64, u32)> {
        // The repeater is the popup's content: one past the popup's node.
        let h = self.highlight.filter(|_| self.menu.open)?;
        Some(((i + Self::MENU + 1) as u32, h as u64, 0))
    }

    fn dismiss(&mut self) -> bool {
        self.menu.dismiss()
    }

    #[cfg(feature = "alloc")]
    fn arena_count(&self) -> usize {
        self.menu.arena_count()
    }

    #[cfg(feature = "alloc")]
    fn arena_mut(&mut self, a: usize) -> Option<fulgurite::arena::ArenaMut<'_>> {
        self.menu.arena_mut(a)
    }

    /// `:expanded` while its menu is open, `:collapsed` while it is not
    /// (M62/T62.7b) — what `observe` publishes as `expanded`.
    fn style_state(&self) -> fulgurite::style::StateSet {
        fulgurite::style::StateSet::expanded(self.menu.open)
    }

    fn node(&self, i: usize) -> &dyn Node {
        if i == 0 {
            self
        } else if i < Self::MENU {
            self.trigger.node(i - Self::TRIGGER)
        } else {
            self.menu.node(i - Self::MENU)
        }
    }

    fn node_mut(&mut self, i: usize) -> &mut dyn Node {
        if i == 0 {
            self
        } else if i < Self::MENU {
            self.trigger.node_mut(i - Self::TRIGGER)
        } else {
            self.menu.node_mut(i - Self::MENU)
        }
    }

    fulgurite::a11y_items! {
    /// A combo box: its name, the option showing, and whether the menu is
    /// open — M54/T54.3 (R15-F3). It reported `GenericContainer` until then.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        use fulgurite::observe::accesskit::Role;
        node.set_role(Role::ComboBox);
        if !self.label.get().is_empty() {
            node.set_label(self.label.get());
        }
        node.set_value(self.trigger.label.as_str());
        // From `style_state` (M62/T62.7b).
        fulgurite::observe::publish_style_state(node, self.style_state());
    }
    }
}

impl<S: 'static, D: 'static> fulgurite::event::Handlers<S> for Select<S, D> {
    fn handler(&self, sel: fulgurite::event::NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        if sel.i == 0 {
            // Only the pass's dismissal question reaches this: an
            // activation passes `inner` only at the node it hit, and the
            // trigger and rows have handlers of their own.
            return if sel.is_dismissal() { self.on_dismiss } else { None };
        }
        if sel.i < Self::MENU {
            return self.trigger.handler(fulgurite::event::NodeSel { i: sel.i - Self::TRIGGER, ..sel });
        }
        self.menu.handler(fulgurite::event::NodeSel { i: sel.i - Self::MENU, ..sel })
    }
}

impl<S: 'static, D: 'static> Select<S, D> {
    /// Name this control for a screen reader (M54/T54.3). A no-op in a build without `a11y`, which
    /// carries no name.
    ///
    /// **Its focusable parts take the name too** (M94/T94.20,
    /// R-h-close-34): the trigger, whose text is the chosen option and is
    /// published as its value, and the menu, the list that takes focus
    /// while it is open. Both were announced without the control's name.
    pub fn set_label(&mut self, label: impl Into<fulgurite::widget::SpokenName>) {
        let label: fulgurite::widget::SpokenName = label.into();
        self.label = label.clone();
        self.trigger.set_name(label.clone());
        self.menu.content.set_label(label.clone());
    }

    /// The name [`set_label`](Self::set_label) wrote. Empty when
    /// nothing did, and in a build without the core's `a11y`, which
    /// stores none (M92/T92.23, R-g-widgets-8).
    pub fn label(&self) -> &str {
        self.label.get()
    }
}
