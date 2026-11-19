//! The pointer shape — `docs/plan-desktop.md` T14.6.
//!
//! `Style::cursor` says what a node wants; this is the half that tells
//! the platform. It is a `match` and a guard, and the guard is the
//! interesting part: setting a window's cursor is a round trip to the
//! display server, and a frame loop that set it unconditionally would
//! make one per frame for a cursor that has not changed.

use fulgurite::style::Cursor;
use winit::window::{CursorIcon, Window};

/// Show `want` if it differs from `shown`, and remember it.
pub fn apply(window: &Window, want: Cursor, shown: &mut Cursor) {
    if want == *shown {
        return;
    }
    *shown = want;
    window.set_cursor(icon(want));
}

/// This framework's cursors to winit's.
///
/// Total, deliberately: every variant maps to a real platform cursor.
/// A shape that cannot be mapped would be a silent no-op, which is why
/// `Cursor` is an enum rather than a string.
///
/// `Cursor` is `#[non_exhaustive]` since M92/T92.23, so the compiler no
/// longer checks that this is total: the match needs a wildcard arm, and
/// the wildcard is that silent no-op. This file's test checks it
/// instead, over `Cursor::ALL`, with *which* icon each arm names
/// (M91/R-l-45).
pub fn icon(c: Cursor) -> CursorIcon {
    match c {
        Cursor::Default => CursorIcon::Default,
        Cursor::Text => CursorIcon::Text,
        Cursor::Pointer => CursorIcon::Pointer,
        Cursor::Grab => CursorIcon::Grab,
        Cursor::Grabbing => CursorIcon::Grabbing,
        Cursor::ColResize => CursorIcon::ColResize,
        Cursor::RowResize => CursorIcon::RowResize,
        Cursor::NotAllowed => CursorIcon::NotAllowed,
        // A shape the core gained and this host has not mapped. The test
        // below fails on it; a user sees the default arrow.
        _ => CursorIcon::Default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M91/R-l-45: **each shape maps to its own platform cursor.** The
    /// match is total, so a transposed arm still compiles, and nothing
    /// called `icon` without a live window: with `ColResize` and
    /// `RowResize` swapped, a divider showed the perpendicular arrow and
    /// the crate's whole suite stayed green. The table is written out by
    /// name, both sides, so it is not the match read back.
    #[test]
    fn every_cursor_maps_to_its_own_platform_icon() {
        let table = [
            (Cursor::Default, CursorIcon::Default, "default"),
            (Cursor::Text, CursorIcon::Text, "text"),
            (Cursor::Pointer, CursorIcon::Pointer, "pointer"),
            (Cursor::Grab, CursorIcon::Grab, "grab"),
            (Cursor::Grabbing, CursorIcon::Grabbing, "grabbing"),
            (Cursor::ColResize, CursorIcon::ColResize, "col-resize"),
            (Cursor::RowResize, CursorIcon::RowResize, "row-resize"),
            (Cursor::NotAllowed, CursorIcon::NotAllowed, "not-allowed"),
        ];
        // Every variant is in the table. `Cursor` is `#[non_exhaustive]`
        // (M92/T92.23), so a `match` here cannot say so; `Cursor::ALL`
        // can, and the core holds it to the enum. A ninth `Cursor` fails
        // here until it has a row, and until `icon` maps it to something
        // other than the wildcard's default arrow.
        println!("the table has {} rows; Cursor::ALL has {}", table.len(), Cursor::ALL.len());
        assert_eq!(table.len(), Cursor::ALL.len(), "a cursor shape has no row in this table");
        let mut wrong = Vec::new();
        for (k, (c, want, css)) in table.iter().enumerate() {
            assert_eq!(Cursor::ALL[k], *c, "setup: the table's rows are not Cursor::ALL's order");
            let got = icon(*c);
            println!("{c:?} -> {got:?} ({}), want {want:?} ({css})", got.name());
            // The CSS name too: what the platform is asked for by.
            if got != *want || got.name() != *css {
                wrong.push(format!("{c:?} maps to {got:?}, not {want:?}"));
            }
        }
        // And no two shapes share an icon.
        let mut names: Vec<&str> = table.iter().map(|(c, _, _)| icon(*c).name()).collect();
        names.sort();
        names.dedup();
        println!("{} of {} mappings wrong (bound 0); {} distinct icons (want {})", wrong.len(), table.len(), names.len(), table.len());
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(names.len(), table.len(), "two cursors map to one platform icon");
    }
}
