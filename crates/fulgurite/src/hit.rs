//! What a point landed on.
//!
//! Hit testing recurses with layout (`Widget::hit`): a container that
//! contains the point asks its children, and the first child that claims
//! it wins. Because containers place children sequentially by measured
//! size and children never escape their parents, at most one child can
//! claim a point — so "first claimant" *is* "deepest node", with no
//! depth bookkeeping.

use crate::desc::Point;

/// Off-table content a node owns, resolved from a point: a repeater row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inner {
    /// Which row of virtualized content.
    pub row: u64,
    /// Node index within that row's template table.
    pub node: u32,
}

/// Where a point landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// Main-table node index.
    pub node: u32,
    /// Virtualized content the node owns, when the point was inside it.
    pub inner: Option<Inner>,
    /// Point relative to the receiving node's origin.
    pub local: Point,
}

/// Whether the press `h` landed on, inside the subtree of `w` (whose root
/// is main-table index `base`), is that subtree's to take — M100/T100.4
/// (R-o-widgets-other-2).
///
/// Walks from the hit node to `w`'s root and answers `true` at the first
/// node that is focusable (a control takes a press by taking focus, and
/// its click or drag follows) or that answers
/// [`Node::takes_press`](crate::widget::Node::takes_press) at the point (a
/// scroller's bar). A node merely *under* the point does not claim it:
/// [`Widget::hit`](crate::widget::Widget::hit) answers the deepest node
/// there, a plain label included, so "some child answers" would be true
/// almost everywhere. A disabled node claims nothing, as it takes nothing
/// (M57/A16).
///
/// A split asks this in its grab margin, and yields the point only when
/// it is `true`: the margin stays the divider's beside a label and is the
/// pane's over a scrollbar or a slider. A row of a repeater (`h.inner`)
/// is judged by the repeater's own node, whose rows are not on this
/// table.
pub fn claims_press<W: crate::widget::Widget>(
    w: &W,
    base: usize,
    st: &[crate::desc::NodeState],
    h: &Hit,
) -> bool {
    let t = W::SUB_TABLE;
    let Some(mut k) = (h.node as usize).checked_sub(base) else { return false };
    if k >= t.len() {
        return false;
    }
    let (px, py) = (st[h.node as usize].pos.x + h.local.x, st[h.node as usize].pos.y + h.local.y);
    loop {
        let s = &st[base + k];
        if s.disabled {
            return false;
        }
        if t[k].is_focusable() || w.node(k).takes_press(Point { x: px - s.pos.x, y: py - s.pos.y }) {
            return true;
        }
        if k == 0 || t[k].parent == crate::desc::NO_PARENT {
            return false;
        }
        k = t[k].parent as usize;
    }
}

/// Does `(x, y)` fall inside this node's laid-out box?
#[inline]
pub fn contains(st: &crate::desc::NodeState, x: f32, y: f32) -> bool {
    x >= st.pos.x && y >= st.pos.y && x < st.pos.x + st.size.w && y < st.pos.y + st.size.h
}

/// The node's box as a rect.
#[inline]
pub fn contains_rect(st: &crate::desc::NodeState) -> crate::display::Rect {
    crate::ops::rect_of(st)
}

/// Whether two rects share any area.
///
/// Used where a construct must report only what is actually on screen —
/// a repeater's window overruns its viewport by construction, and those
/// rows are clipped from paint and rejected by hit, so they must not be
/// announced to AccessKit or the agent either (F4.7).
#[inline]
pub fn rects_overlap(a: crate::display::Rect, b: crate::display::Rect) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}
