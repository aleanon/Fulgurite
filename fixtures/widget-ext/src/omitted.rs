//! **R-g-feat-4's showing, and never part of a build that passes.** A
//! hand-written `impl Node` that omits `node_count!()` on purpose.
//!
//! `Node::node_count` is required in every build since M92/T92.23, so
//! this is E0046 with and without the core's `observe`. Before, the
//! method existed only under `observe`: this file built, and stopped
//! building the day any crate in the graph turned the agent on.
//! `scripts/check_feature_seam.sh` compiles it both ways and reads the
//! error.

use fulgurite::cx::LayoutCx;
use fulgurite::desc::{Constraints, NodeDesc, NodeState, Point, Size, NO_PARENT};
use fulgurite::display::Painter;
use fulgurite::style::{Fields, Seed, Style};
use fulgurite::widget::{Node, Widget};

pub struct Bare;

impl Widget for Bare {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = "bare";

    fn type_defaults() -> Style {
        Style::default()
    }

    const SEEDS: &'static [Seed] = &[Seed::new(Self::KIND, Self::type_defaults, Fields::of(&[Fields::VISIBLE]))];
}

impl Node for Bare {
    fn layout(&mut self, _cx: &mut LayoutCx, _limits: Constraints, _style: &[Style], _st: &mut [NodeState], _i: usize) -> Size {
        Size::default()
    }
    fn place(&mut self, at: Point, _style: &[Style], st: &mut [NodeState], i: usize) {
        st[i].pos = at;
    }
    fn paint(&self, _st: &[NodeState], _i: usize, _out: &mut dyn Painter) {}
    fn hit(&self, _st: &[NodeState], _i: usize, _x: f32, _y: f32) -> Option<fulgurite::Hit> {
        None
    }
    fn kind_name(&self) -> &'static str {
        <Self as Widget>::KIND
    }
    fn defaults(&self) -> Style {
        <Self as Widget>::type_defaults()
    }
    fn node(&self, _i: usize) -> &dyn Node {
        self
    }
    fn node_mut(&mut self, _i: usize) -> &mut dyn Node {
        self
    }
    // No `fulgurite::node_count!();` here. That is the point.
}
