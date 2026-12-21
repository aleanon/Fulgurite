//! **A toggle paints the border its style names, in its own shape** —
//! M104/T104.4, issue #3 (`docs/plan-issues-m104.md`).
//!
//! `CheckBox`, `Radio` and `Switch` filled their body and drew their mark,
//! and never stroked a border, so `border-width` and `border-color` on one
//! did nothing and the sheet lint called them unread. Each shape strokes
//! with the radius its body is filled with: a checkbox its style's radius,
//! a radio and a switch half their height whatever the style's radius is
//! (`ops::border` strokes with the style's radius, so it would put a
//! square ring around a round radio). The ring is drawn over the body and
//! under the mark, and a toggle with no border records exactly what it did
//! before: its body and its mark, nothing else.

use fulgurite::display::{Cmd, Color, DisplayList};
use fulgurite::{Constraints, LayoutCx, Node, NodeState, Point, Style};
use fulgurite_widgets::toggle::{CheckBox, Radio, Switch};

const RING: Color = Color(200, 30, 30, 255);
/// A style radius none of the round shapes uses, so a ring stroked with it
/// cannot pass for one stroked with the shape's own.
const STYLE_RADIUS: f32 = 3.0;

/// What `w` paints at its default size, under its defaults with `border`
/// (width) and [`STYLE_RADIUS`], on or off.
fn painted<W: Node>(w: &mut W, border: u8) -> (Vec<Cmd>, f32) {
    let mut s: Style = w.defaults();
    s.radius = STYLE_RADIUS;
    s.border_width = border;
    s.border_color = RING;
    let style = [s; 1];
    let mut st = [NodeState::default(); 1];
    let limits = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 80.0 };
    let mut metrics = fulgurite::cx::BlockMetrics;
    let mut cx = LayoutCx::new(&mut metrics);
    w.layout(&mut cx, limits, &style, &mut st, 0);
    w.place(Point { x: 0.0, y: 0.0 }, &style, &mut st, 0);
    let mut l = DisplayList::new();
    w.paint(&st, 0, &mut l);
    (l.cmds.to_vec(), st[0].size.h)
}

fn name(c: &Cmd) -> &'static str {
    match c {
        Cmd::RoundedRect { .. } => "RoundedRect",
        Cmd::StrokedRect { .. } => "StrokedRect",
        Cmd::Line { .. } => "Line",
        _ => "other",
    }
}

/// Each shape, on and off: the ring is stroked once, in the shape's own
/// radius, after the body; and with no border nothing is stroked.
fn check<W: Node>(shape: &str, mut make: impl FnMut(bool) -> W, shape_radius: impl Fn(f32) -> f32) {
    for on in [false, true] {
        let (plain, _) = painted(&mut make(on), 0);
        let (ringed, h) = painted(&mut make(on), 2);
        let want = shape_radius(h);
        println!(
            "{shape} on={on}: unbordered {:?}; bordered {:?}",
            plain.iter().map(name).collect::<Vec<_>>(),
            ringed.iter().map(name).collect::<Vec<_>>()
        );
        assert!(
            !plain.iter().any(|c| matches!(c, Cmd::StrokedRect { .. })),
            "{shape} on={on}: a toggle with no border stroked one"
        );
        let rings: Vec<(usize, f32, f32, Color)> = ringed
            .iter()
            .enumerate()
            .filter_map(|(k, c)| match c {
                Cmd::StrokedRect { color, radius, width, .. } => Some((k, *radius, *width, *color)),
                _ => None,
            })
            .collect();
        assert_eq!(rings.len(), 1, "{shape} on={on}: {} ring(s) stroked, not 1", rings.len());
        let (k, radius, width, color) = rings[0];
        println!("  ring at command {k}: radius {radius} (the shape's {want}), width {width}, {color:?}");
        assert_eq!((width, color), (2.0, RING), "{shape} on={on}: the ring is not the style's border");
        assert_eq!(radius, want, "{shape} on={on}: the ring's radius is {radius}, the body's {want}");
        // Over the body, which is the first command: a ring under it is
        // painted over and never seen.
        assert!(k >= 1, "{shape} on={on}: the ring is command {k}, under the body");
        // And everything else is what the unbordered toggle painted.
        let rest: Vec<Cmd> = ringed.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, c)| *c).collect();
        assert_eq!(rest, plain, "{shape} on={on}: the border changed what else the toggle paints");
    }
}

/// Red at the base: "checkbox on=false: 0 ring(s) stroked, not 1".
///
/// *Injections:* the radio stroked through `ops::border` (the style's
/// radius): "radio on=false: the ring's radius is 3, the body's 12"; the
/// ring stroked before the body: "checkbox on=false: the ring is command 0,
/// under the body".
#[test]
fn each_toggle_strokes_its_border_in_its_own_shape() {
    check("checkbox", |on| CheckBox::<()> { on, ..Default::default() }, |_| STYLE_RADIUS);
    check("radio", |on| Radio::<()> { on, ..Default::default() }, |h| h / 2.0);
    check("switch", |on| Switch::<()> { on, ..Default::default() }, |h| h / 2.0);
}

/// The seed declares the border, so a `border` rule on a toggle is read,
/// and the sheet lint does not report it (`W1010`).
#[test]
fn each_toggle_declares_its_border() {
    use fulgurite::style::Fields;
    use fulgurite::Widget;
    for (kind, reads) in [
        ("checkbox", CheckBox::<()>::SEEDS[0].reads),
        ("radio", Radio::<()>::SEEDS[0].reads),
        ("switch", Switch::<()>::SEEDS[0].reads),
    ] {
        println!("{kind}: reads {reads:?}");
        assert!(reads.contains(Fields::BORDER), "{kind}'s seed does not declare BORDER");
    }
}
