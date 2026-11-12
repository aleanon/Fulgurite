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
/// `Cursor` is a closed enum rather than a string.
/// Total is what the compiler checks; *which* icon each arm names is the
/// table in this file's test (M91/R-l-45).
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
        // Every variant is in the table: an exhaustive match with no
        // wildcard, so a ninth `Cursor` does not compile here until it
        // has a row.
        let row = |c: Cursor| match c {
            Cursor::Default => 0,
            Cursor::Text => 1,
            Cursor::Pointer => 2,
            Cursor::Grab => 3,
            Cursor::Grabbing => 4,
            Cursor::ColResize => 5,
            Cursor::RowResize => 6,
            Cursor::NotAllowed => 7,
        };
        let mut wrong = Vec::new();
        for (k, (c, want, css)) in table.iter().enumerate() {
            assert_eq!(row(*c), k, "setup: the table's rows are out of order");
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
