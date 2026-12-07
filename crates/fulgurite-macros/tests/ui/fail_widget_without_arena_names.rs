//! M91/T91.42 (`docs/plan-lss.md` §2.3): **`Widget::ARENA_NAMES` is
//! required.** A wrapper that inherited a default of "none" would drop
//! every row-template name beneath it from `include_lss!`'s check, and
//! nothing would say so; with no default, the compiler names the impl.
use fulgurite::desc::{Constraints, NodeDesc, NodeState, Size, NO_PARENT};
use fulgurite::display::Painter;
use fulgurite::style::{Seed, Style};
use fulgurite::widget::{Node, Widget};
use fulgurite::LayoutCx;

struct Leaf;

impl Widget for Leaf {
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = "leaf";
    const SEEDS: &'static [Seed] = &[Seed::unlinted("leaf", <Leaf as Widget>::type_defaults)];
}

impl Node for Leaf {
    fn layout(&mut self, _: &mut LayoutCx, _: Constraints, _: &[Style], _: &mut [NodeState], _: usize) -> Size {
        Size { w: 0.0, h: 0.0 }
    }
    fn paint(&self, _: &[NodeState], _: usize, _: &mut dyn Painter) {}
    fulgurite::leaf_common!(Leaf, 0, nohit);
}

fn main() {}
