//! **Widgets written outside the framework** — M92/T92.23, and the two
//! the book's "Writing your own widget" chapter includes (M92/T92.94).
//!
//! One hand-written leaf, [`Meter`], and one hand-written container,
//! [`Framed`], in a crate that has no `a11y` and no `observe` feature.
//! The meter's accessibility entry and its audit probe are gated where
//! those features live, in the core, by
//! [`fulgurite::a11y_items!`] and [`fulgurite::observe_items!`]: so in a
//! graph where anything turned the core's feature on, the meter speaks,
//! and in a firmware graph it carries neither method.
//!
//! Before M92 the only way to write those two overrides was a `cfg` on a
//! feature of the widget crate's own, mirrored by hand in every manifest
//! above it. The showcase's own navigation got that wrong (R-g-api-7).

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

// ANCHOR: imports
use fulgurite::cx::LayoutCx;
use fulgurite::desc::{Constraints, NodeDesc, NodeState, Size, NO_PARENT};
use fulgurite::display::Painter;
use fulgurite::event::{EventCtx, Handlers, NodeSel};
use fulgurite::ops::{rect_of, record_painted, resolve_self};
use fulgurite::style::{Fields, Seed, Style};
use fulgurite::widget::{Node, Widget};
// ANCHOR_END: imports

#[cfg(feature = "omit-node-count")]
mod omitted;

pub mod framed;
pub use framed::Framed;

/// **A `Toggle` written as a literal, every field named** — M92/T92.23
/// (R-g-widgets-8). The one widget whose fields are all public.
///
/// It compiles whether or not the core has `a11y`, because `label` is a
/// field of one type in both builds. It was `#[cfg(feature = "a11y")] pub
/// label: &'static str`: this literal was E0560 without the widget
/// crate's `a11y` (no such field), and the literal without `label` was
/// E0063 with it (missing field). `scripts/check_feature_seam.sh` builds
/// this crate both ways.
pub fn muted() -> fulgurite_widgets::CheckBox<()> {
    fulgurite_widgets::Toggle {
        on: true,
        on_toggle: Some(|_, _| {}),
        mark: fulgurite::display::Color(255, 255, 255, 255),
        label: fulgurite::widget::SpokenName::new("Mute"),
    }
}

// ANCHOR: widget
/// A level between 0 and 1, drawn as a bar.
#[derive(Default)]
pub struct Meter {
    /// The level, clamped when painted.
    pub level: f32,
}

impl Widget for Meter {
    // A leaf is one node, one level deep, and its size does not depend
    // on a share of its parent's leftover space.
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    // Its table is its own entry: no parent yet (the container that
    // splices it sets one), no children, no flags.
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];
    // What `Selector::Kind("meter")` matches and the agent reports.
    const KIND: &'static str = "meter";

    // The type's defaults: never a function of an instance.
    fn type_defaults() -> Style {
        Style::default()
    }

    // One seed per node: the kind, its defaults, and the style fields
    // this widget READS, which is what the `W1010` lint holds a rule to.
    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, Fields::of(&[Fields::VISIBLE, Fields::COLOR]))];
    // No `Repeat` or `List` row template beneath a leaf.
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
}
// ANCHOR_END: widget

// ANCHOR: node
impl Node for Meter {
    fn layout(&mut self, _cx: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
        let size = resolve_self(limits, &style[i], Size { w: 120.0, h: 8.0 });
        record_painted(st, i, limits, size, &style[i])
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let r = rect_of(&st[i]);
        let w = (r[2] - r[0]) * self.level.clamp(0.0, 1.0);
        out.rect([r[0], r[1], r[0] + w, r[3]], st[i].fg);
    }

    // `place`, `hit`, `kind_name`, `defaults`, `node`, `node_mut`, the
    // required `node_count`, and the static accessibility walk.
    fulgurite::leaf_common!(Meter, 0, nohit);

    // What a screen reader and the agent are told. The method exists on
    // `Node` only when the CORE is built with `a11y`, so it is gated
    // there: this crate has no feature to forget.
    fulgurite::a11y_items! {
        fn observe(
            &self,
            _st: &[NodeState],
            _i: usize,
            _id: u64,
            node: &mut fulgurite::observe::accesskit::Node,
            _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::NodeId, fulgurite::observe::AkNode)>,
        ) {
            node.set_role(fulgurite::observe::accesskit::Role::Meter);
            node.set_numeric_value(self.level as f64);
        }
    }

    // The agent's audit: likewise the core's `observe`.
    fulgurite::observe_items! {
        fn stats(&self, out: &mut fulgurite::desc::NodeStats) {
            let _ = out;
        }
    }
}
// ANCHOR_END: node

// ANCHOR: handlers
/// A meter is shown, not pressed: it has no handler for any application.
impl<S> Handlers<S> for Meter {
    fn handler(&self, _sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}
// ANCHOR_END: handlers
