//! **Every pixel the frames since a cursor changed is inside the damage the
//! agent reports since it** — M99/T99.0 (`docs/plan-review-fixes-a78486f0.md`,
//! R8 §3 A; the family gate for R-n-agent-1, -2 and -3, Q1).
//!
//! `ui.lastChange` and `ui.lastDamage` are computed from what the journal
//! signs (`crates/fulgurite-agent/src/journal.rs`). Every earlier test of
//! them asked whether the journal noticed what its author expected it to
//! notice: a container's seven fields, a leaf's own paint, its box. This
//! one asks the window (rule 14): for each step it notes the agent's frame,
//! applies the step, pumps to idle on the fake clock, takes the union of
//! `ui.lastDamage`'s regions since that frame, renders the frame before and
//! the last frame **in full** (not through damage), and asserts every
//! physical pixel that differs lies inside the union mapped to physical
//! pixels, one pixel of slack for the snap. The reporter's list is never the
//! domain; the frames are.
//!
//! **The domain is mechanical** (rules 1, 4, 16), over the shared catalogue
//! (`crates/fulgurite-widgets/tests/catalogue`), every kind its table holds
//! and every node of each (printed, "kinds N"), plus a small fixture of its
//! own for what the catalogue cannot exhibit ([`Extra`]: a column with room
//! on its main axis, a wrap of several lines, a row with room across it).
//! The session shapes with the shell's pinned face and renders through it,
//! so a weight, a pitch or an alignment moves glyphs on every machine
//! alike:
//!
//! - **(a) properties.** Every row of the `.lss` property table
//!   (`fulgurite_lss::lower::PROPERTIES`, held to `Patch`'s setters by
//!   `tools/source-index/tests/lss_setters.rs`), `box-shadow` split into its
//!   three setters (spread, offset, colour) and every colour also given a
//!   palette role, so every setter is a step. Each is applied to **every
//!   node of one kind at a time** through a kind selector, over a base that
//!   makes it visible (a fill, a border, a shadow, a text colour), from one
//!   value to a second. Each property must change pixels on at least one
//!   kind (printed "steps N, steps that changed pixels M (bound >= 1)"), or
//!   name why it cannot here: `margin`, `opacity` and `align-self` are
//!   applied only under the core's opt-in `margin` and `opacity` features,
//!   and the pinned stack has one face, so a weight draws no new glyph.
//! - **(b) events.** Every [`EventKind`] decided by an exhaustive `match`
//!   ([`event_steps`]): pointer, wheel, keys and text sent to every node
//!   that has a box, a Tab through the focus chain with focus visible, and a
//!   control's overlay opened and closed while it holds focus. Every node
//!   starts from a fresh session; the tests are chunked by kind, so every
//!   node of one kind is judged in one test.
//! - **(c) palette.** The palette changed under a focused, visible ring.
//!
//! Families run at scale 1 and at scale 2 (R8's seam 4: the ring's outset
//! and the mapping's rounding). A step pumps until the session asks for no
//! further frame — not animating, no deadline within a second, and nothing
//! left for the next frame ([`Session::more_deferred`], as the window loop
//! asks) — handing each frame to the agent as the window does.
//!
//! **What it cannot see**: a change whose pixels are identical before and
//! after (that is no damage owed), and paint only the live window does over
//! a session (the panic screen, the reload bar), which their own live drives
//! check. It asserts nothing about over-reporting, which `just
//! widget-drive` bounds.
//!
//! [`KNOWN`] entries are keyed by (step, kind, scale), so one entry cannot
//! mask a second member of another kind, and a stale entry fails.

#[path = "../../fulgurite-widgets/tests/catalogue/mod.rs"]
mod catalogue;

use std::collections::{BTreeMap, BTreeSet};

use fulgurite::event::{ActionKind, EventKind, Key, KeyKind, Mods, Pan, PointerButton, TouchPhase};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Action, App, Color, Event};
use fulgurite_shell::session::{Crashing, FrameSource, Local, Screen, Session};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;
use serde_json::Value;

/// The page the session clears to.
const PAGE: Color = Color(255, 255, 255, 255);
/// Every fixture's logical width.
const WIDTH: f32 = 400.0;
/// The catalogue's logical height: every node of it laid out inside it
/// (asserted by [`Gate::new`]).
const HEIGHT: f32 = 2600.0;
/// Frames a step may present before it is called settled: a hang ceiling,
/// not a wait (the clock is the fake one `Session::frame` is handed).
const CEILING: usize = 90;

/// **The members found red when the gate was written**, each keyed by its
/// step and the kind it was applied to, the scales it misses at (a bit
/// each: 1 for scale 1, 2 for scale 2), and the finding whose fix closes
/// it. A step that misses pixels and is not here fails; an entry here whose
/// step ran and missed nothing fails too, so a fix removes its entries; and
/// [`known_entries_name_real_steps`] refuses one naming a step or a kind
/// the gate does not have.
const KNOWN: &[(&str, &str, u8, &str)] = &[
    ("Action:Collapse", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("Action:Collapse", "colorpicker", 3, "R-n-agent-3"),
    ("Action:Collapse", "combobox", 3, "R-n-agent-3"),
    ("Action:Collapse", "datepicker", 3, "R-n-agent-3"),
    ("Action:Collapse", "filepicker", 3, "R-n-agent-3"),
    ("Action:Collapse", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("Action:Collapse", "picklist", 3, "R-n-agent-3"),
    ("Action:Collapse", "textinput", 3, "R-n-agent-3"),
    ("Action:Collapse", "timepicker", 3, "R-n-agent-3"),
    ("Action:Decrement", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("Action:Default", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("Action:Expand", "colorpicker", 3, "R-n-agent-3"),
    ("Action:Expand", "datepicker", 3, "R-n-agent-3"),
    ("Action:Expand", "filepicker", 3, "R-n-agent-3"),
    ("Action:Expand", "timepicker", 3, "R-n-agent-3"),
    ("Action:Focus", "bottomnav", 3, "R-n-agent-2"),
    ("Action:Focus", "button", 3, "R-n-agent-2"),
    ("Action:Focus", "checkbox", 3, "R-n-agent-2"),
    ("Action:Focus", "collapsible", 3, "R-n-agent-2"),
    ("Action:Focus", "colorpicker", 3, "R-n-agent-2"),
    ("Action:Focus", "datepicker", 3, "R-n-agent-2"),
    ("Action:Focus", "filepicker", 3, "R-n-agent-2"),
    ("Action:Focus", "menubar", 3, "R-n-agent-2"),
    ("Action:Focus", "numberinput", 3, "R-n-agent-2"),
    ("Action:Focus", "radio", 3, "R-n-agent-2"),
    ("Action:Focus", "rangeslider", 3, "R-n-agent-2"),
    ("Action:Focus", "searchinput", 3, "R-n-agent-2"),
    ("Action:Focus", "slider", 3, "R-n-agent-2"),
    ("Action:Focus", "switch", 3, "R-n-agent-2"),
    ("Action:Focus", "tabs", 3, "R-n-agent-2"),
    ("Action:Focus", "textarea", 3, "R-n-agent-2"),
    ("Action:Focus", "textinput", 3, "R-n-agent-2"),
    ("Action:Focus", "timepicker", 3, "R-n-agent-2"),
    ("Action:Focus", "videotrack", 3, "R-n-agent-2"),
    ("Action:Focus:chain", "colorpicker", 3, "R-n-agent-2"),
    ("Action:Increment", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("Focus", "combobox", 3, "R-n-agent-3"),
    ("Focus", "picklist", 3, "R-n-agent-3"),
    ("Focus", "textinput", 3, "R-n-agent-3"),
    ("Key:Backspace", "searchinput", 3, "R-n-agent-2"),
    ("Key:Backspace", "textinput", 3, "R-n-agent-2"),
    ("Key:Delete", "searchinput", 3, "R-n-agent-2"),
    ("Key:Delete", "textinput", 3, "R-n-agent-2"),
    ("Key:Down", "button", 3, "R-n-agent-2"),
    ("Key:Down", "checkbox", 3, "R-n-agent-2"),
    ("Key:Down", "collapsible", 3, "R-n-agent-2"),
    ("Key:Down", "colorpicker", 3, "R-n-agent-2"),
    ("Key:Down", "datepicker", 3, "R-n-agent-2"),
    ("Key:Down", "filepicker", 3, "R-n-agent-2"),
    ("Key:Down", "menubar", 3, "R-n-agent-2"),
    ("Key:Down", "radio", 3, "R-n-agent-2"),
    ("Key:Down", "switch", 3, "R-n-agent-2"),
    ("Key:Down", "timepicker", 3, "R-n-agent-2"),
    ("Key:Enter", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("Key:Enter", "colorpicker", 3, "R-n-agent-2"),
    ("Key:Enter", "datepicker", 3, "R-n-agent-2"),
    ("Key:Enter", "filepicker", 3, "R-n-agent-2"),
    ("Key:Enter", "menubar", 3, "R-n-agent-2"),
    ("Key:Enter", "textinput", 3, "R-n-agent-2"),
    ("Key:Enter", "timepicker", 3, "R-n-agent-2"),
    ("Key:Enter:overlay", "colorpicker", 3, "R-n-agent-2"),
    ("Key:Escape", "contextmenu", 3, "R-n-agent-3"),
    ("Key:Escape", "label", 3, "R-n-agent-3"),
    ("Key:Escape:overlay", "colorpicker", 3, "R-n-agent-2"),
    ("Key:Left", "button", 3, "R-n-agent-2"),
    ("Key:Left", "checkbox", 3, "R-n-agent-2"),
    ("Key:Left", "collapsible", 3, "R-n-agent-2"),
    ("Key:Left", "menubar", 3, "R-n-agent-1"),
    ("Key:Left", "radio", 3, "R-n-agent-2"),
    ("Key:Left", "switch", 3, "R-n-agent-2"),
    ("Key:Right", "button", 3, "R-n-agent-2"),
    ("Key:Right", "checkbox", 3, "R-n-agent-2"),
    ("Key:Right", "menubar", 3, "R-n-agent-1"),
    ("Key:Right", "radio", 3, "R-n-agent-2"),
    ("Key:Right", "switch", 3, "R-n-agent-2"),
    ("Key:Space", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("Key:Space", "colorpicker", 3, "R-n-agent-2"),
    ("Key:Space", "datepicker", 3, "R-n-agent-2"),
    ("Key:Space", "filepicker", 3, "R-n-agent-2"),
    ("Key:Space", "menubar", 3, "R-n-agent-2"),
    ("Key:Space", "timepicker", 3, "R-n-agent-2"),
    ("Key:Tab", "bottomnav", 3, "R-n-agent-2"),
    ("Key:Tab", "button", 3, "R-n-agent-2"),
    ("Key:Tab", "checkbox", 3, "R-n-agent-2"),
    ("Key:Tab", "collapsible", 3, "R-n-agent-2"),
    ("Key:Tab", "colorpicker", 3, "R-n-agent-2"),
    ("Key:Tab", "datepicker", 3, "R-n-agent-2"),
    ("Key:Tab", "filepicker", 3, "R-n-agent-2"),
    ("Key:Tab", "menubar", 3, "R-n-agent-2"),
    ("Key:Tab", "numberinput", 3, "R-n-agent-2"),
    ("Key:Tab", "radio", 3, "R-n-agent-2"),
    ("Key:Tab", "searchinput", 3, "R-n-agent-2"),
    ("Key:Tab", "slider", 3, "R-n-agent-2"),
    ("Key:Tab", "switch", 3, "R-n-agent-2"),
    ("Key:Tab", "tabs", 3, "R-n-agent-2"),
    ("Key:Tab", "textarea", 3, "R-n-agent-2"),
    ("Key:Tab", "textinput", 3, "R-n-agent-2"),
    ("Key:Tab", "timepicker", 3, "R-n-agent-2"),
    ("Key:Tab", "videotrack", 3, "R-n-agent-2"),
    ("Key:Tab:chain", "Ui", 3, "R-n-agent-2"),
    ("Key:Up", "button", 3, "R-n-agent-2"),
    ("Key:Up", "checkbox", 3, "R-n-agent-2"),
    ("Key:Up", "radio", 3, "R-n-agent-2"),
    ("Key:Up", "switch", 3, "R-n-agent-2"),
    ("Key:Up", "textinput", 3, "R-n-agent-2"),
    ("PointerDown", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("PointerDown", "colorpicker", 3, "R-n-agent-3"),
    ("PointerDown", "combobox", 3, "R-n-agent-3"),
    ("PointerDown", "datepicker", 3, "R-n-agent-3"),
    ("PointerDown", "filepicker", 3, "R-n-agent-3"),
    ("PointerDown", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("PointerDown", "picklist", 3, "R-n-agent-3"),
    ("PointerDown", "textinput", 3, "R-n-agent-3"),
    ("PointerDown", "timepicker", 3, "R-n-agent-3"),
    ("PointerDown:secondary", "contextmenu", 3, "R-n-agent-3"),
    ("PointerDown:secondary", "label", 3, "R-n-agent-3"),
    ("PointerLeft", "linechart", 3, "R-n-agent-3"),
    ("PointerMove", "linechart", 3, "R-n-agent-3"),
    ("PointerMove", "menubar", 3, "R-n-agent-1"),
    ("PointerUp", "colorpicker", 3, "R-n-agent-3"),
    ("PointerUp", "datepicker", 3, "R-n-agent-3"),
    ("PointerUp", "filepicker", 3, "R-n-agent-3"),
    ("PointerUp", "timepicker", 3, "R-n-agent-3"),
    ("PointerUp", "toast-close", 3, "R-n-agent-1, R-n-agent-3"),
    ("Text", "searchinput", 3, "R-n-agent-2"),
    ("Text", "textinput", 3, "R-n-agent-2"),
    ("Touch:begin", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("Touch:begin", "combobox", 3, "R-n-agent-3"),
    ("Touch:begin", "contextmenu", 3, "R-n-agent-3"),
    ("Touch:begin", "label", 3, "R-n-agent-3"),
    ("Touch:begin", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("Touch:begin", "picklist", 3, "R-n-agent-3"),
    ("Touch:begin", "textinput", 3, "R-n-agent-3"),
    ("Touch:end", "linechart", 3, "R-n-agent-3"),
    ("align", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("align", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("align", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "colorpicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "commandlist", 3, "R-n-agent-3"),
    ("align-self", "datepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "image", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "label", 1, "R-n-agent-3"),
    ("align-self", "menu", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "menubar", 3, "R-n-agent-3"),
    ("align-self", "optionlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "picklist", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "timepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("align-self", "video", 2, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "colorpicker", 3, "R-n-agent-3"),
    ("aspect-ratio", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "datepicker", 3, "R-n-agent-3"),
    ("aspect-ratio", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "image", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "label", 3, "R-n-agent-3"),
    ("aspect-ratio", "menu", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "menubar", 3, "R-n-agent-3"),
    ("aspect-ratio", "optionlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "picklist", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("aspect-ratio", "timepicker", 3, "R-n-agent-3"),
    ("aspect-ratio", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("border-color", "icon", 3, "R-n-agent-1"),
    ("border-radius", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("border-radius", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("border-radius", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("border-radius", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("border-radius", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("border-radius", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("border-radius", "colorpad", 3, "R-n-agent-3"),
    ("border-radius", "commandlist", 3, "R-n-agent-3"),
    ("border-radius", "optionlist", 3, "R-n-agent-3"),
    ("border-radius", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("border-width", "icon", 3, "R-n-agent-1"),
    ("box-shadow:colour", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:colour", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:colour", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:colour", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:colour", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:colour", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:colour", "colorpad", 3, "R-n-agent-3"),
    ("box-shadow:colour", "commandlist", 3, "R-n-agent-3"),
    ("box-shadow:colour", "optionlist", 3, "R-n-agent-3"),
    ("box-shadow:colour", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:offset", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:offset", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:offset", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:offset", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:offset", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:offset", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:offset", "colorpad", 3, "R-n-agent-3"),
    ("box-shadow:offset", "commandlist", 3, "R-n-agent-3"),
    ("box-shadow:offset", "optionlist", 3, "R-n-agent-3"),
    ("box-shadow:offset", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:spread", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:spread", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:spread", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:spread", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:spread", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:spread", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("box-shadow:spread", "colorpad", 3, "R-n-agent-3"),
    ("box-shadow:spread", "commandlist", 3, "R-n-agent-3"),
    ("box-shadow:spread", "optionlist", 3, "R-n-agent-3"),
    ("box-shadow:spread", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "barchart", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "bottomnav", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "button", 3, "R-n-agent-3"),
    ("color", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "checkbox", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "colorpicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "commandlist", 3, "R-n-agent-3"),
    ("color", "datepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "icon", 3, "R-n-agent-1"),
    ("color", "image", 3, "R-n-agent-3"),
    ("color", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "linechart", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "navigationrail", 3, "R-n-agent-3"),
    ("color", "numberinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "optionlist", 3, "R-n-agent-3"),
    ("color", "picklist", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "piechart", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "pin", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "progressbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "radio", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "rangeslider", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "scrollview", 3, "R-n-agent-1"),
    ("color", "searchfield", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "skeleton", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "slider", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "spinner", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "switch", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "tabs", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "textarea", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "textinput", 3, "R-n-agent-3"),
    ("color", "timepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("color", "video", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "avatar", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "badge", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "barchart", 3, "R-n-agent-3"),
    ("color:role", "bottomnav", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "button", 2, "R-n-agent-3"),
    ("color:role", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "checkbox", 3, "R-n-agent-3"),
    ("color:role", "chip", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "commandlist", 3, "R-n-agent-3"),
    ("color:role", "contextmenu", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "datagrid", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "drawer", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "glass", 3, "R-n-agent-3"),
    ("color:role", "icon", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "image", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "label", 3, "R-n-agent-3"),
    ("color:role", "labelled", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "linechart", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "markdown", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "modal", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "navigationrail", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "numberinput", 3, "R-n-agent-3"),
    ("color:role", "optionlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "pagination", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "paintbox", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "panegrid", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "picklist", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "piechart", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "pin", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "popup", 3, "R-n-agent-3"),
    ("color:role", "progressbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "pulltorefresh", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "radio", 3, "R-n-agent-3"),
    ("color:role", "rangeslider", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "richtext", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "richtexteditor", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "rule", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "scrollview", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "searchfield", 3, "R-n-agent-3"),
    ("color:role", "select", 3, "R-n-agent-3"),
    ("color:role", "selectable", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "sheet", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "skeleton", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "slider", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "spacer", 3, "R-n-agent-3"),
    ("color:role", "spinner", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "splitpane", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "switch", 3, "R-n-agent-3"),
    ("color:role", "textinput", 3, "R-n-agent-3"),
    ("color:role", "timepicker", 3, "R-n-agent-3"),
    ("color:role", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "tooltip", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "tree", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "vectortext", 3, "R-n-agent-1, R-n-agent-3"),
    ("color:role", "video", 3, "R-n-agent-1"),
    ("disabled", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("disabled", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("disabled", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("disabled", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("disabled", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("disabled", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("disabled", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("disabled", "collapsible", 3, "R-n-agent-1"),
    ("disabled", "colorpad", 3, "R-n-agent-3"),
    ("disabled", "commandlist", 3, "R-n-agent-3"),
    ("disabled", "icon", 3, "R-n-agent-1"),
    ("disabled", "label", 3, "R-n-agent-3"),
    ("disabled", "optionlist", 3, "R-n-agent-3"),
    ("disabled", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("disabled", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("disabled", "video", 3, "R-n-agent-1"),
    ("focus-ring", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("font-size", "appbar", 3, "R-n-agent-1"),
    ("font-size", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("font-size", "collapsible", 3, "R-n-agent-1"),
    ("font-size", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("font-size", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("font-size", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("font-size", "video", 3, "R-n-agent-1"),
    ("height", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "barchart", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "bottomnav", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "checkbox", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "colorpicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "commandlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "datepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "image", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "linechart", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "menu", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "navigationrail", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "numberinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "optionlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "panegrid", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "picklist", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "piechart", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "pin", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "progressbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "pulltorefresh", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "radio", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "rangeslider", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "scrollview", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "searchfield", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "searchinput", 3, "R-n-agent-1"),
    ("height", "skeleton", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "slider", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "spacer", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "spinner", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "splitpane", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "switch", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "tabs", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "textarea", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "timepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("height", "toast-close", 3, "R-n-agent-1, R-n-agent-3"),
    ("hover-dim", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("hover-dim", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("hover-dim", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("hover-dim", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("hover-dim", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("hover-dim", "colorpad", 3, "R-n-agent-3"),
    ("hover-dim", "commandlist", 3, "R-n-agent-3"),
    ("hover-dim", "optionlist", 3, "R-n-agent-3"),
    ("hover-dim", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("justify-content", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("justify-content", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("justify-content", "commandlist", 3, "R-n-agent-3"),
    ("justify-content", "navigationrail", 3, "R-n-agent-1, R-n-agent-3"),
    ("justify-content", "optionlist", 3, "R-n-agent-3"),
    ("justify-content", "panegrid", 3, "R-n-agent-1, R-n-agent-3"),
    ("justify-content", "pin", 3, "R-n-agent-1, R-n-agent-3"),
    ("justify-content", "pulltorefresh", 3, "R-n-agent-1, R-n-agent-3"),
    ("justify-content", "scrollview", 3, "R-n-agent-1, R-n-agent-3"),
    ("justify-content", "spacer", 3, "R-n-agent-1, R-n-agent-3"),
    ("justify-content", "splitpane", 3, "R-n-agent-1, R-n-agent-3"),
    ("justify-content", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("line-height", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin", "commandlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin", "menubar", 3, "R-n-agent-3"),
    ("margin", "optionlist", 3, "R-n-agent-3"),
    ("margin", "toast", 3, "R-n-agent-1"),
    ("margin-bottom", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin-bottom", "appbar", 3, "R-n-agent-1"),
    ("margin-bottom", "collapsible", 3, "R-n-agent-1"),
    ("margin-bottom", "colorpad", 3, "R-n-agent-3"),
    ("margin-bottom", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin-right", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin-right", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin-right", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin-right", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin-right", "commandlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin-right", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin-right", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin-right", "menubar", 3, "R-n-agent-3"),
    ("margin-right", "optionlist", 3, "R-n-agent-3"),
    ("margin-right", "toast", 3, "R-n-agent-1"),
    ("margin-top", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("margin-top", "collapsible", 3, "R-n-agent-1"),
    ("margin-top", "colorpad", 3, "R-n-agent-3"),
    ("margin-top", "searchfield", 3, "R-n-agent-1"),
    ("margin-top", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "bottomnav", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "colorpicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "commandlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "datepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "image", 3, "R-n-agent-1"),
    ("max-height", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "numberinput", 3, "R-n-agent-3"),
    ("max-height", "optionlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "searchfield", 3, "R-n-agent-3"),
    ("max-height", "tabs", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "textarea", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-height", "textinput", 3, "R-n-agent-3"),
    ("max-height", "timepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-width", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-width", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-width", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-width", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-width", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-width", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-width", "colorpad", 3, "R-n-agent-3"),
    ("max-width", "commandlist", 3, "R-n-agent-3"),
    ("max-width", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-width", "optionlist", 3, "R-n-agent-3"),
    ("max-width", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-width", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("max-width", "videotrack", 3, "R-n-agent-3"),
    ("min-height", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "bottomnav", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "checkbox", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "colorpicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "commandlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "datepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "image", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "menu", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "numberinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "optionlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "picklist", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "progressbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "radio", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "rangeslider", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "searchfield", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "skeleton", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "slider", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "spinner", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "switch", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "tabs", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "textarea", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-height", "timepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("min-width", "colorpad", 3, "R-n-agent-3"),
    ("min-width", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("opacity", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("opacity", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("opacity", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("opacity", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("opacity", "colorpad", 3, "R-n-agent-3"),
    ("opacity", "commandlist", 3, "R-n-agent-3"),
    ("opacity", "optionlist", 3, "R-n-agent-3"),
    ("opacity", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("opacity", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "barchart", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "bottomnav", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "checkbox", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "colorpicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "commandlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "datepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "image", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "linechart", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "menu", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "navigationrail", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "numberinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "optionlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "panegrid", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "picklist", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "piechart", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "pin", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "progressbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "pulltorefresh", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "radio", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "rangeslider", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "scrollview", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "searchfield", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "skeleton", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "slider", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "spacer", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "spinner", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "splitpane", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "switch", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "tabs", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "textarea", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "timepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("overflow", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "collapsible", 3, "R-n-agent-1"),
    ("padding", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "colorpicker", 3, "R-n-agent-3"),
    ("padding", "commandlist", 3, "R-n-agent-3"),
    ("padding", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "optionlist", 3, "R-n-agent-3"),
    ("padding", "picklist", 3, "R-n-agent-3"),
    ("padding", "pin", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "pulltorefresh", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "searchfield", 3, "R-n-agent-1"),
    ("padding", "searchinput", 3, "R-n-agent-1"),
    ("padding", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding", "toast-close", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "barchart", 3, "R-n-agent-3"),
    ("padding-bottom", "bottomnav", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "checkbox", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "colorpicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "commandlist", 3, "R-n-agent-3"),
    ("padding-bottom", "datepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "image", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "linechart", 3, "R-n-agent-3"),
    ("padding-bottom", "menu", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "navigationrail", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "numberinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "optionlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "panegrid", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "picklist", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "piechart", 3, "R-n-agent-3"),
    ("padding-bottom", "pin", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "progressbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "pulltorefresh", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "radio", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "rangeslider", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "scrollview", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "searchfield", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "skeleton", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "slider", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "spacer", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "spinner", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "splitpane", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "switch", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "tabs", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "textarea", 3, "R-n-agent-3"),
    ("padding-bottom", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "timepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-bottom", "toast", 3, "R-n-agent-1"),
    ("padding-left", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-left", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-left", "appbar", 3, "R-n-agent-1"),
    ("padding-left", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-left", "collapsible", 3, "R-n-agent-1"),
    ("padding-left", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-left", "commandlist", 3, "R-n-agent-3"),
    ("padding-left", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-left", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-left", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-left", "optionlist", 3, "R-n-agent-3"),
    ("padding-left", "searchfield", 3, "R-n-agent-1"),
    ("padding-left", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-left", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "Ui", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "collapsible", 3, "R-n-agent-1"),
    ("padding-right", "colorpad", 3, "R-n-agent-3"),
    ("padding-right", "commandlist", 3, "R-n-agent-3"),
    ("padding-right", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "optionlist", 3, "R-n-agent-3"),
    ("padding-right", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-right", "searchfield", 3, "R-n-agent-1"),
    ("padding-right", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "Ui", 3, "R-n-agent-3"),
    ("padding-top", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "colorpicker", 3, "R-n-agent-3"),
    ("padding-top", "commandlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "glass", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "menubar", 3, "R-n-agent-3"),
    ("padding-top", "optionlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "picklist", 3, "R-n-agent-3"),
    ("padding-top", "pin", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "pulltorefresh", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "searchinput", 3, "R-n-agent-1"),
    ("padding-top", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("padding-top", "toast-close", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "bottomnav", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "colorpad", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "colorpicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "commandlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "datepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "image", 3, "R-n-agent-1"),
    ("row-gap", "label", 3, "R-n-agent-3"),
    ("row-gap", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "numberinput", 2, "R-n-agent-3"),
    ("row-gap", "optionlist", 3, "R-n-agent-3"),
    ("row-gap", "searchfield", 3, "R-n-agent-3"),
    ("row-gap", "tabs", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "textarea", 3, "R-n-agent-3"),
    ("row-gap", "textinput", 3, "R-n-agent-3"),
    ("row-gap", "timepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("row-gap", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "Ui", 3, "R-n-agent-3"),
    ("spacing", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "colorpad", 3, "R-n-agent-3"),
    ("spacing", "commandlist", 3, "R-n-agent-3"),
    ("spacing", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "optionlist", 3, "R-n-agent-3"),
    ("spacing", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("spacing", "videotrack", 3, "R-n-agent-3"),
    ("text-align", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-align", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-align", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-align", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-align", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-align", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-align", "colorpad", 3, "R-n-agent-3"),
    ("text-align", "commandlist", 3, "R-n-agent-3"),
    ("text-align", "icon", 3, "R-n-agent-1"),
    ("text-align", "optionlist", 3, "R-n-agent-3"),
    ("text-align", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-decoration", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-overflow", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-overflow", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-overflow", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-overflow", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-overflow", "colorpad", 3, "R-n-agent-3"),
    ("text-overflow", "commandlist", 3, "R-n-agent-3"),
    ("text-overflow", "label", 3, "R-n-agent-3"),
    ("text-overflow", "optionlist", 3, "R-n-agent-3"),
    ("text-overflow", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("text-overflow", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "avatar", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "badge", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "barchart", 3, "R-n-agent-3"),
    ("visible", "bottomnav", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "chip", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "collapsible", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "colorpad", 3, "R-n-agent-3"),
    ("visible", "colorpicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "combobox", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "commandlist", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "contextmenu", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "datagrid", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "datepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "drawer", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "filepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "glass", 3, "R-n-agent-3"),
    ("visible", "icon", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "image", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "labelled", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "markdown", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "menubar", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "modal", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "navigationrail", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "numberinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "optionlist", 3, "R-n-agent-3"),
    ("visible", "pagination", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "paintbox", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "panegrid", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "picklist", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "piechart", 3, "R-n-agent-3"),
    ("visible", "pin", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "popup", 3, "R-n-agent-3"),
    ("visible", "progressbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "pulltorefresh", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "rangeslider", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "richtext", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "richtexteditor", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "rule", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "scrollview", 3, "R-n-agent-3"),
    ("visible", "searchfield", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "select", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "selectable", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "sheet", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "skeleton", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "slider", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "spacer", 3, "R-n-agent-3"),
    ("visible", "spinner", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "splitpane", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "textarea", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "textinput", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "timepicker", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "tooltip", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "tree", 3, "R-n-agent-1, R-n-agent-3"),
    ("visible", "vectortext", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "Aligned", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "Extra", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "Justified", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "Ui", 3, "R-n-agent-3"),
    ("width", "Wrapped", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "appbar", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "button", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "card", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "colorpad", 3, "R-n-agent-3"),
    ("width", "colorpicker", 3, "R-n-agent-3"),
    ("width", "commandlist", 3, "R-n-agent-3"),
    ("width", "fixed", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "label", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "menubar", 3, "R-n-agent-3"),
    ("width", "optionlist", 3, "R-n-agent-3"),
    ("width", "picklist", 3, "R-n-agent-3"),
    ("width", "pin", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "pop", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "pulltorefresh", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "searchinput", 3, "R-n-agent-1"),
    ("width", "toast", 3, "R-n-agent-1, R-n-agent-3"),
    ("width", "toast-close", 3, "R-n-agent-1, R-n-agent-3"),
];

/// Per (step, kind): pixels changed, pixels missed, and the physical box
/// of the missed ones.
type Misses = BTreeMap<(String, String), (usize, usize, Option<[u32; 4]>)>;

/// The smallest box holding both.
fn hull(a: Option<[u32; 4]>, b: Option<[u32; 4]>) -> Option<[u32; 4]> {
    match (a, b) {
        (Some(a), Some(b)) => Some([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]),
        (a, b) => a.or(b),
    }
}

/// Fold `from` into `into`, so two nodes of one kind add up rather than
/// the second replacing the first.
fn merge(into: &mut Misses, from: Misses) {
    for (k, (c, m, f)) in from {
        let e = into.entry(k).or_insert((0, 0, None));
        e.0 += c;
        e.1 += m;
        e.2 = hull(e.2, f);
    }
}

/// The failures over one test's steps at one scale: a miss no [`KNOWN`]
/// entry names, and a [`KNOWN`] entry for this scale whose step ran here
/// and missed nothing.
fn verdict(family: &str, scale: f32, misses: &Misses) -> Vec<String> {
    let bit = if scale == 1.0 { 1 } else { 2 };
    let mut bad = Vec::new();
    for ((key, kind), (changed, missed, first)) in misses {
        let known = KNOWN.iter().find(|(k, n, sc, _)| k == key && n == kind && sc & bit != 0);
        match (missed, known) {
            (0, Some((_, _, _, id))) => bad.push(format!("{family} at scale {scale}: KNOWN ({key}, {kind}) [{id}] no longer misses: remove it")),
            (0, None) | (_, Some(_)) => {}
            (m, None) => {
                bad.push(format!("{family} at scale {scale}: {key} on {kind}: {m} of {changed} changed pixels outside the damage, in the physical box {first:?}"))
            }
        }
    }
    bad
}

/// A screen that draws nothing: the gate renders the host's list itself.
struct Blind;

impl Screen for Blind {
    fn present(&mut self, _src: &mut dyn FrameSource, _page: Color) -> fulgurite_shell::session::FrameTimes {
        Default::default()
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        None
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
}


/// One step's verdict.
struct Judged {
    changed: usize,
    missed: usize,
    /// The physical box of the missed pixels.
    bbox: [u32; 4],
}

struct Gate<A: App + 'static> {
    s: Local<A, Crashing>,
    scale: f32,
    w: u32,
    h: u32,
    /// The last full render, in physical pixels: the "before" of the next
    /// step.
    last: Vec<u8>,
    /// Steps judged, per (step, kind).
    misses: Misses,
    steps: usize,
    canvas: Canvas,
    /// Rules every step's sheet starts with: the fixture's own layout,
    /// which a step's rule, coming after, overrides.
    prelude: &'static str,
}

/// The shell's pinned test face, parsed once for every session.
fn face() -> std::sync::Arc<dyn fulgurite_shell::fonts::Fonts> {
    static FACE: std::sync::OnceLock<std::sync::Arc<fulgurite_shell::text::FontStack>> = std::sync::OnceLock::new();
    FACE.get_or_init(|| {
        let bytes: &'static [u8] = include_bytes!("fonts/DejaVuSans.ttf");
        std::sync::Arc::new(fulgurite_shell::text::FontStack::from_bytes(bytes, None).expect("the pinned face parses"))
    })
    .clone()
}

/// A gradient for `background-fill: 1` to name.
const FILLS: [fulgurite::style::Fill; 1] = [fulgurite::style::Fill::new(
    fulgurite::display::Stops::two(Color(220, 40, 40, 255), Color(40, 40, 220, 255)),
    fulgurite::display::GradShape::Linear { angle: 0.0 },
)];

/// The catalogue, built as its own tests build it.
fn catalogue_app() -> catalogue::CatApp {
    catalogue::CatApp { ui: catalogue::build() }
}

impl<A: App + 'static> Gate<A> {
    fn new(app: A, scale: f32, height: f32) -> Self {
        let (w, h) = ((WIDTH * scale).round() as u32, (height * scale).round() as u32);
        let mut host: Host<A> = Host::new(app, w, h);
        host.set_scale(scale);
        host.set_fills(&FILLS);
        let mut s = Local::from_host(host, "damage-covers", PAGE, Crashing);
        // The shell's pinned face, so text has glyphs a weight, a pitch and
        // an alignment can move, on every machine alike.
        s.set_fonts(Some(face()));
        let mut g = Gate { s, scale, w, h, last: Vec::new(), misses: BTreeMap::new(), steps: 0, canvas: Canvas::with_font(w, h, &*face()), prelude: "" };
        g.settle();
        g.last = g.render();
        let bottom = g.s.host.states.iter().skip(1).map(|s| s.pos.y + s.size.h).fold(0.0f32, f32::max);
        assert!(bottom <= height, "setup: the fixture reaches y={bottom}, past the {height} px window");
        g
    }

    fn rpc(&mut self, method: &str, params: Value) -> Value {
        let req = serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
        let r: Value = serde_json::from_str(&self.s.agent(&req, &mut Blind)).expect("the reply is JSON");
        assert!(r.get("error").is_none(), "{method} failed: {r}");
        r["result"].clone()
    }

    /// The agent's frame now: the `since` a step's damage is read from.
    fn cursor(&mut self) -> u64 {
        self.rpc("ui.lastChange", serde_json::json!({}))["frame"].as_u64().expect("ui.lastChange names its frame")
    }

    /// Pump until nothing is moving and no timer is due within a second, or
    /// the ceiling; each frame is handed to the journal as the window does.
    fn settle(&mut self) {
        for _ in 0..CEILING {
            let more = self.s.frame(16.0, self.w, self.h);
            self.s.agent_frame_done(Default::default());
            let due = self.s.next_deadline_ms().is_some_and(|d| d <= 1000.0);
            // As the window loop asks (`fulgurite-winit`): a frame that
            // left work for the next (an overlay settled after paint, focus
            // owed a move into it) draws again with no input.
            if !more && !due && !self.s.more_deferred() {
                return;
            }
        }
    }

    /// The whole frame, through the face the session shapes with, as the
    /// window's canvas draws it.
    fn render(&mut self) -> Vec<u8> {
        let c = &mut self.canvas;
        c.clear(PAGE);
        self.s.host.render(c);
        c.pixels.clone()
    }

    /// Judge what `apply` did: every pixel it changed must be inside the
    /// damage reported since.
    fn step(&mut self, key: &str, kind: &str, apply: impl FnOnce(&mut Self)) -> Judged {
        let since = self.cursor();
        apply(self);
        self.settle();
        let after = self.render();
        let dmg = self.rpc("ui.lastDamage", serde_json::json!({ "since": since }));
        assert_ne!(dmg["truncated"], true, "{key} on {kind}: the journal's history did not reach the step's start");
        let regions: Vec<[f32; 4]> = dmg["regions"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|r| {
                        let v = |k: usize| r[k].as_f64().unwrap_or(0.0) as f32;
                        let s = self.scale;
                        [(v(0) * s).floor() - 1.0, (v(1) * s).floor() - 1.0, (v(2) * s).ceil() + 1.0, (v(3) * s).ceil() + 1.0]
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut j = Judged { changed: 0, missed: 0, bbox: [u32::MAX, u32::MAX, 0, 0] };
        for (k, (a, b)) in self.last.chunks_exact(4).zip(after.chunks_exact(4)).enumerate() {
            if a == b {
                continue;
            }
            j.changed += 1;
            let (x, y) = ((k as u32 % self.w) as f32, (k as u32 / self.w) as f32);
            if !regions.iter().any(|r| x >= r[0] && x < r[2] && y >= r[1] && y < r[3]) {
                j.missed += 1;
                let b = &mut j.bbox;
                *b = [b[0].min(x as u32), b[1].min(y as u32), b[2].max(x as u32 + 1), b[3].max(y as u32 + 1)];
            }
        }
        self.last = after;
        self.steps += 1;
        let e = self.misses.entry((key.to_owned(), kind.to_owned())).or_insert((0, 0, None));
        e.0 += j.changed;
        e.1 += j.missed;
        if j.missed > 0 {
            e.2 = hull(e.2, Some(j.bbox));
        }
        j
    }

    /// The kinds of the catalogue's table, each with the first node of it.
    fn kinds(&self) -> Vec<(&'static str, usize)> {
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for i in 0..<A::Tree as Widget>::NODE_COUNT {
            let k = Node::node(self.s.host.app.tree(), i).kind_name();
            if seen.insert(k) {
                out.push((k, i));
            }
        }
        out
    }

    fn sheet(&mut self, src: &str) {
        let src = &format!("{}\n{src}", self.prelude);
        let rules = fulgurite_shell::lss::load_str("damage_covers.lss", src, None)
            .unwrap_or_else(|e| panic!("setup: the step's sheet does not parse: {e}\n{src}"));
        // The rules live for the session, as an application's do.
        let rules: &'static [fulgurite::Rule] = Box::leak(rules.into_boxed_slice());
        self.s.host.set_stylesheet(rules);
    }

    fn centre(&self, i: usize) -> Option<(f32, f32)> {
        let st = self.s.host.states.get(i)?;
        (st.size.w > 0.0 && st.size.h > 0.0).then(|| (st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0))
    }

    fn post(&mut self, ev: Event) {
        Session::post(&mut self.s, ev);
    }
}

/// A property's two values, and why it may change no pixel here.
struct Prop {
    key: String,
    decl: &'static str,
    a: &'static str,
    b: &'static str,
    /// Why no step of it may change a pixel in this gate, if so.
    exempt: Option<&'static str>,
    /// Declarations before it that give it something to act on: a box too
    /// small for its text or content, or a main axis with room to spare.
    room: &'static str,
}

/// **Every `.lss` property, two values each**, from the table the parser
/// lowers with. A `Takes` added to the table fails this `match` until it
/// has values.
fn props() -> Vec<Prop> {
    use fulgurite_lss::lower::Takes as T;
    let mut out = Vec::new();
    for p in fulgurite_lss::lower::PROPERTIES {
        let (a, b, exempt): (&str, &str, Option<&str>) = match p.takes {
            T::Length => ("140px", "60px", None),
            T::Edges => ("2px", "10px 4px", None),
            T::Px => ("2px", "12px", None),
            T::Edge => ("2px", "9px", None),
            T::MarginEdges | T::MarginEdge => (
                "2px",
                "10px",
                (!fulgurite::ops::HONOURS_MARGIN).then_some("the core's `margin` feature is off in this build: no kind honours a margin"),
            ),
            T::Limit => {
                if p.name.starts_with("min") {
                    ("20px", "160px", None)
                } else {
                    ("400px", "30px", None)
                }
            }
            T::Ratio => ("auto", "4 / 1", None),
            T::Justify => ("start", "end", None),
            T::LineGap => ("2px", "12px", None),
            T::Align => (
                "start",
                "end",
                (p.name == "align-self" && !fulgurite::ops::HONOURS_ALIGN_SELF)
                    .then_some("a parent honours `align-self` only with the core's `margin` feature, off in this build"),
            ),
            T::BoxOverflow => ("visible", "clip", None),
            T::Bool => {
                if p.name == "visible" {
                    ("true", "false", None)
                } else {
                    ("false", "true", None)
                }
            }
            T::Cursor => ("default", "pointer", Some("a cursor is read off the hovered node by the window, and draws nothing")),
            T::Byte => {
                if p.name == "focus-ring" {
                    ("2px", "6px", Some("the ring is drawn only round keyboard focus, which family (b) and (c) set"))
                } else {
                    ("1px", "5px", None)
                }
            }
            T::Colour => ("#204080ff", "#c03020ff", None),
            T::Weight => ("400", "800", Some("the pinned stack has one face, so every weight draws the same glyphs")),
            T::BoxShadow => continue,
            T::Dim => ("0.1", "0.6", Some("a dim shades a hovered or pressed node, and this family neither hovers nor presses")),
            T::LineHeight => ("1", "2", None),
            T::Index => ("0", "1", None),
            T::Overflow => ("wrap", "ellipsis", None),
            T::TextAlign => ("start", "end", None),
            T::TextDecoration => ("none", "underline", None),
            T::Millis => ("0ms", "300ms", Some("a duration is read when a pointer bit flips, and changes no frame by itself")),
            T::Opacity => (
                "1",
                "0.4",
                (!fulgurite::ops::HONOURS_OPACITY).then_some("the core's `opacity` feature is off in this build: no kind fades"),
            ),
            T::Number => continue,
        };
        let room = match p.takes {
            T::Overflow => "width: 24px;",
            T::BoxOverflow => "height: 12px; width: 40px;",
            T::Justify => "width: fill; height: 160px;",
            T::LineGap => "width: 90px;",
            _ => "",
        };
        out.push(Prop { key: p.name.to_owned(), decl: p.name, a, b, exempt, room });
        if p.role_setter.is_some() {
            out.push(Prop { key: format!("{}:role", p.name), decl: p.name, a: "#204080ff", b: "$accent", exempt: None, room: "" });
        }
    }
    // `box-shadow` is three setters (`ALSO`): each moved alone.
    out.push(Prop { key: "box-shadow:spread".into(), decl: "box-shadow", a: "0px 2px 4px rgb(0 0 0 / 40%)", b: "0px 2px 16px rgb(0 0 0 / 40%)", exempt: None, room: "" });
    out.push(Prop { key: "box-shadow:offset".into(), decl: "box-shadow", a: "0px 2px 8px rgb(0 0 0 / 40%)", b: "12px 12px 8px rgb(0 0 0 / 40%)", exempt: None, room: "" });
    out.push(Prop { key: "box-shadow:colour".into(), decl: "box-shadow", a: "0px 2px 8px rgb(0 0 0 / 40%)", b: "0px 2px 8px rgb(200 0 0 / 80%)", exempt: None, room: "" });
    out
}

/// What makes each property able to show on a kind: a fill, a border, a
/// shadow and a text colour.
const BASE: &str = "background: #e0e4ecff; border-width: 2px; border-color: #405060ff; box-shadow: 0px 2px 6px rgb(0 0 0 / 40%); color: #202020ff;";

/// **What the catalogue cannot exhibit** (rule 16), in a fixture of its
/// own: a derived column with room on its main axis (`justify-content`; the
/// catalogue's root has a `Spacer` that takes all of it), a derived wrap of
/// several lines (`row-gap`; no catalogue container wraps), and a derived
/// row whose children have room across it (`align-self`).
#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Justified {
    a: fulgurite_widgets::ops::Label<String>,
    b: fulgurite_widgets::ops::Label<String>,
}

#[derive(fulgurite::StaticTree, Default)]
#[widget(wrap, spacing = 4.0)]
struct Wrapped {
    a: fulgurite_widgets::ops::Label<String>,
    b: fulgurite_widgets::ops::Label<String>,
    c: fulgurite_widgets::ops::Label<String>,
    d: fulgurite_widgets::ops::Label<String>,
}

#[derive(fulgurite::StaticTree, Default)]
#[widget(row, spacing = 4.0)]
struct Aligned {
    a: fulgurite_widgets::ops::Label<String>,
    b: fulgurite_widgets::ops::Fixed,
}

#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Extra {
    justified: Justified,
    wrapped: Wrapped,
    aligned: Aligned,
    /// A scroller with somewhere to scroll, in a box narrower than the
    /// window, so its thumb is outside its content's box: the catalogue's
    /// holds one line.
    scroll: fulgurite_widgets::ScrollView<fulgurite_widgets::ops::Label<String>>,
}

#[derive(fulgurite::App, Default)]
struct ExtraApp {
    #[tree]
    ui: Extra,
}

fn extra_app() -> ExtraApp {
    let mut app = ExtraApp::default();
    for (l, t) in [(&mut app.ui.justified.a, "top"), (&mut app.ui.justified.b, "below")] {
        l.set(t.into());
    }
    for (l, t) in [(&mut app.ui.wrapped.a, "one"), (&mut app.ui.wrapped.b, "two"), (&mut app.ui.wrapped.c, "three"), (&mut app.ui.wrapped.d, "four")] {
        l.set(t.into());
    }
    app.ui.aligned.a.set("short".into());
    app.ui.scroll.content.set("one\ntwo\nthree\nfour\nfive\nsix\nseven\neight".into());
    app.ui.aligned.b = fulgurite_widgets::ops::Fixed { w: 20.0, h: 80.0 };
    app
}

/// The extra fixture, its scroller given a box smaller than its content.
fn extra_gate(scale: f32) -> Gate<ExtraApp> {
    let mut g = Gate::new(extra_app(), scale, 400.0);
    g.prelude = "scrollview { height: 40px; width: 120px; }";
    g.sheet("");
    g.settle();
    g.last = g.render();
    g
}

/// Family (a) over the properties `pick` keeps, on one fixture: each from
/// its first value to its second on every node of one kind, kind by kind.
fn properties<A: App + 'static>(
    g: &mut Gate<A>,
    pick: &impl Fn(usize) -> bool,
    per: &mut BTreeMap<String, (usize, usize)>,
) {
    let kinds = g.kinds();
    let props: Vec<Prop> = props().into_iter().enumerate().filter(|(n, _)| pick(*n)).map(|(_, p)| p).collect();
    for (kind, _) in &kinds {
        for p in &props {
            let a = format!("{kind} {{ {BASE} {} {}: {}; }}", p.room, p.decl, p.a);
            let b = format!("{kind} {{ {BASE} {} {}: {}; }}", p.room, p.decl, p.b);
            g.step(&p.key, kind, |g| g.sheet(&a));
            let j = g.step(&p.key, kind, |g| g.sheet(&b));
            let e = per.entry(p.key.clone()).or_default();
            e.0 += 1;
            e.1 += usize::from(j.changed > 0);
        }
    }
    g.step("reset", "Ui", |g| g.sheet(""));
}

fn properties_at(scale: f32, chunk: usize, of: usize) {
    let pick = |n: usize| n % of == chunk;
    let mut per = BTreeMap::new();
    let mut cat = Gate::new(catalogue_app(), scale, HEIGHT);
    properties(&mut cat, &pick, &mut per);
    let mut extra = extra_gate(scale);
    properties(&mut extra, &pick, &mut per);
    let mine: Vec<Prop> = props().into_iter().enumerate().filter(|(n, _)| pick(*n)).map(|(_, p)| p).collect();
    let (kc, ke) = (cat.kinds().len(), extra.kinds().len());
    println!(
        "damage-covers (a) properties at scale {scale}: the catalogue's {kc} kinds and the extra fixture's {ke}, every node of each; properties {} of {} (chunk {chunk} of {of}); {} steps; features: margin {}, opacity {}, align-self {}, rich-style (std)",
        mine.len(),
        props().len(),
        cat.steps + extra.steps,
        fulgurite::ops::HONOURS_MARGIN,
        fulgurite::ops::HONOURS_OPACITY,
        fulgurite::ops::HONOURS_ALIGN_SELF,
    );
    let mut misses = std::mem::take(&mut cat.misses);
    merge(&mut misses, std::mem::take(&mut extra.misses));
    let mut bad = verdict("(a)", scale, &misses);
    for p in &mine {
        let (steps, changed) = per.get(&p.key).copied().unwrap_or_default();
        println!("  property {}: steps {steps}, steps that changed pixels {changed} (bound >= 1){}", p.key, p.exempt.map_or(String::new(), |w| format!(", exempt: {w}")));
        if p.exempt.is_none() && changed == 0 {
            bad.push(format!("(a) property {}: no step changed a pixel, so the gate proved nothing about it", p.key));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Family (b)'s steps for one kind of event, or why it reaches no node.
/// **Exhaustive**: a kind added in core does not compile here until it is
/// decided.
fn event_steps(k: EventKind) -> Result<&'static str, &'static str> {
    use EventKind as E;
    match k {
        E::PointerDown | E::PointerUp | E::PointerMove | E::PointerLeft | E::PointerCancel => Ok("pointer"),
        E::Hover => Err("synthesised by dispatch from a PointerMove, which the pointer steps send"),
        E::Scroll => Ok("wheel"),
        E::Key | E::Text | E::Modifiers => Ok("keys"),
        E::Focus => Ok("window"),
        E::Leave => Ok("window"),
        E::ScrollEnd => Ok("wheel"),
        E::Linger => Err("posted by the host's own hover timer after a still pointer, which the pointer steps' settle runs"),
        E::Reveal => Err("offered by the framework's reveal to a scroller, never posted by a window"),
        E::Touch => Ok("touch"),
        E::Action => Ok("actions"),
        E::Visibility => Ok("window"),
        E::ContextRequest => Ok("pointer"),
        E::Menu => Ok("window"),
        E::Theme => Ok("window"),
    }
}

/// Every key, by kind, for the key steps. Exhaustive over [`KeyKind`].
fn key_of(k: KeyKind) -> Key {
    match k {
        KeyKind::Enter => Key::Enter,
        KeyKind::Space => Key::Space,
        KeyKind::Escape => Key::Escape,
        KeyKind::Tab => Key::Tab,
        KeyKind::Backspace => Key::Backspace,
        KeyKind::Delete => Key::Delete,
        KeyKind::Left => Key::Left,
        KeyKind::Right => Key::Right,
        KeyKind::Up => Key::Up,
        KeyKind::Down => Key::Down,
        KeyKind::Home => Key::Home,
        KeyKind::End => Key::End,
        KeyKind::PageUp => Key::PageUp,
        KeyKind::PageDown => Key::PageDown,
        KeyKind::Insert => Key::Insert,
        KeyKind::Char => Key::Char('a'),
        KeyKind::F => Key::F(2),
        KeyKind::Menu => Key::Menu,
    }
}

/// Every action, by kind, for the action steps. Exhaustive over
/// [`ActionKind`].
fn action_of(k: ActionKind) -> Action {
    match k {
        ActionKind::Default => Action::Default,
        ActionKind::Increment => Action::Increment,
        ActionKind::Decrement => Action::Decrement,
        ActionKind::SetValue => Action::SetValue(0.5),
        ActionKind::Expand => Action::Expand,
        ActionKind::Collapse => Action::Collapse,
        ActionKind::Focus => Action::Focus,
        ActionKind::ContextMenu => Action::ContextMenu,
        ActionKind::ScrollPage => Action::ScrollPage { dx: 0, dy: 1 },
    }
}

/// Every step name the gate can take, for [`known_entries_name_real_steps`].
fn step_names() -> BTreeSet<String> {
    let mut out: BTreeSet<String> = props().into_iter().map(|p| p.key).collect();
    for n in [
        "reset", "PointerMove", "PointerDown", "PointerUp", "PointerCancel", "PointerDown:secondary", "PointerUp:secondary",
        "ContextRequest", "PointerLeft", "Scroll", "Scroll:x", "ScrollEnd", "Scroll:back", "Touch:begin", "Touch:end", "Key:Tab",
        "Text", "Focus", "Leave", "Visibility", "Menu", "Theme", "Key:Tab:chain", "Action:Focus:chain", "Scroll:overflowing", "Key:Enter:overlay", "Key:Escape:overlay", "palette",
    ] {
        out.insert(n.into());
    }
    out.extend(ActionKind::ALL.iter().map(|k| format!("Action:{k:?}")));
    out.extend(KeyKind::ALL.iter().map(|k| format!("Key:{k:?}")));
    out
}

fn kind_at<A: App + 'static>(g: &Gate<A>, i: usize) -> &'static str {
    Node::node(g.s.host.app.tree(), i).kind_name()
}

/// Family (b): every decided event kind, to every node with a box. Each
/// node starts from a fresh session, so one node's state does not decide
/// what the next one's steps can show.
fn events_at(scale: f32, chunk: usize, of: usize) {
    let applies: BTreeSet<&str> = EventKind::ALL.iter().filter_map(|&k| event_steps(k).ok()).collect();
    let skipped: Vec<_> = EventKind::ALL.iter().filter_map(|&k| event_steps(k).err().map(|w| (k, w))).collect();
    let n = <catalogue::Ui as Widget>::NODE_COUNT;
    let mut all = Misses::new();
    let mut steps = 0;
    // Chunked by kind, so every node of one kind is judged in one test and
    // a `KNOWN` entry that stops missing is seen to.
    let kinds: Vec<&str> = Gate::new(catalogue_app(), scale, HEIGHT).kinds().into_iter().map(|(k, _)| k).collect();
    let mine = |i: usize| -> bool {
        let k = Node::node(&catalogue::build(), i).kind_name();
        kinds.iter().position(|&n| n == k).is_some_and(|p| p % of == chunk)
    };
    let nodes: Vec<usize> = (0..n).filter(|&i| mine(i)).collect();
    for &i in &nodes {
        let mut g = Gate::new(catalogue_app(), scale, HEIGHT);
        let Some((x, y)) = g.centre(i) else { continue };
        let kind = kind_at(&g, i);
        if applies.contains("pointer") {
            g.step("PointerMove", kind, |g| g.post(Event::PointerMove { x, y }));
            g.step("PointerDown", kind, |g| g.post(Event::down(x, y)));
            g.step("PointerUp", kind, |g| g.post(Event::up(x, y)));
            g.step("PointerDown", kind, |g| g.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 }));
            g.step("PointerCancel", kind, |g| g.post(Event::PointerCancel { x, y }));
            g.step("PointerDown:secondary", kind, |g| g.post(Event::PointerDown { x, y, button: PointerButton::Right, clicks: 1 }));
            g.step("PointerUp:secondary", kind, |g| g.post(Event::PointerUp { x, y, button: PointerButton::Right }));
            g.step("ContextRequest", kind, |g| g.post(Event::ContextRequest { x, y }));
            g.step("Key:Escape", kind, |g| {
                g.post(Event::Key { key: Key::Escape, down: true });
                g.post(Event::Key { key: Key::Escape, down: false });
            });
            g.step("PointerLeft", kind, |g| g.post(Event::PointerLeft));
        }
        if applies.contains("wheel") {
            g.step("PointerMove", kind, |g| g.post(Event::PointerMove { x, y }));
            g.step("Scroll", kind, |g| g.post(Event::Scroll { x, y, dx: Pan::ZERO, dy: -40.0 }));
            g.step("Scroll:x", kind, |g| g.post(Event::Scroll { x, y, dx: Pan::from_px(-40.0), dy: 0.0 }));
            g.step("ScrollEnd", kind, |g| g.post(Event::ScrollEnd));
            g.step("Scroll:back", kind, |g| g.post(Event::Scroll { x, y, dx: Pan::from_px(40.0), dy: 40.0 }));
        }
        if applies.contains("touch") {
            g.step("Touch:begin", kind, |g| g.post(Event::Touch { id: 1, x, y, phase: TouchPhase::Begin }));
            g.step("Touch:end", kind, |g| g.post(Event::Touch { id: 1, x, y, phase: TouchPhase::End }));
        }
        if applies.contains("actions") {
            for &ak in ActionKind::ALL {
                let a = action_of(ak);
                g.step(&format!("Action:{ak:?}"), kind, |g| g.post(Event::Action { node: i as u32, action: a }));
            }
        }
        if applies.contains("keys") {
            // Focus it by the platform's action, then make focus visible as
            // a keyboard would, so the ring is drawn.
            g.step("Action:Focus", kind, |g| {
                g.post(Event::Action { node: i as u32, action: Action::Focus });
            });
            if g.s.host.input.focus == Some(i as u32) {
                g.step("Key:Tab", kind, |g| {
                    g.post(Event::Modifiers(Mods::SHIFT));
                    g.post(Event::Key { key: Key::Tab, down: true });
                    g.post(Event::Key { key: Key::Tab, down: false });
                    g.post(Event::Modifiers(Mods::NONE));
                });
                g.step("Key:Tab", kind, |g| {
                    g.post(Event::Key { key: Key::Tab, down: true });
                    g.post(Event::Key { key: Key::Tab, down: false });
                });
                for &kk in KeyKind::ALL {
                    if kk == KeyKind::Tab {
                        continue;
                    }
                    let key = format!("Key:{kk:?}");
                    g.step(&key, kind, |g| {
                        g.post(Event::Key { key: key_of(kk), down: true });
                        g.post(Event::Key { key: key_of(kk), down: false });
                    });
                }
                g.step("Text", kind, |g| g.post(Event::Text { ch: 'x' }));
            }
        }
        if applies.contains("window") {
            g.step("Focus", kind, |g| g.post(Event::Focus { gained: false }));
            g.step("Focus", kind, |g| g.post(Event::Focus { gained: true }));
            g.step("Leave", kind, |g| g.post(Event::Leave));
            g.step("Visibility", kind, |g| g.post(Event::Visibility { visible: false }));
            g.step("Visibility", kind, |g| g.post(Event::Visibility { visible: true }));
            g.step("Menu", kind, |g| g.post(Event::Menu { id: 1 }));
            g.step("Theme", kind, |g| g.post(Event::Theme { dark: true }));
        }
        steps += g.steps;
        merge(&mut all, std::mem::take(&mut g.misses));
    }
    println!(
        "damage-covers (b) events at scale {scale}, nodes {} of {n}, kinds {} of {} (chunk {chunk} of {of}, by kind), {steps} steps",
        nodes.len(),
        kinds.iter().enumerate().filter(|(p, _)| p % of == chunk).count(),
        kinds.len()
    );
    for (k, w) in &skipped {
        println!("  {k:?}: not sent: {w}");
    }
    let bad = verdict("(b)", scale, &all);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Family (b)'s chain and overlay steps and family (c): a Tab through the
/// whole focus chain with focus visible, a control's overlay opened and
/// closed under its ring, and a palette change under it.
fn chain_at(scale: f32) {
    let mut g = Gate::new(catalogue_app(), scale, HEIGHT);
    let mut tabs = 0;
    let mut seen = BTreeSet::new();
    let mut first_focus = None;
    loop {
        g.step("Key:Tab:chain", "Ui", |g| {
            g.post(Event::Key { key: Key::Tab, down: true });
            g.post(Event::Key { key: Key::Tab, down: false });
        });
        tabs += 1;
        let Some(f) = g.s.host.input.focus else { break };
        // Round to the first again, or a hang ceiling: a control may keep
        // focus over a Tab of its own (a range slider's second thumb).
        let first = *first_focus.get_or_insert(f);
        seen.insert(f);
        if (f == first && seen.len() > 1) || tabs > 300 {
            break;
        }
    }
    println!("damage-covers (b) chain at scale {scale}: {tabs} Tabs over {} focusable nodes (bound >= 20)", seen.len());
    assert!(seen.len() >= 20, "setup: the Tab chain reached {} nodes", seen.len());
    // A picker's trigger, in the Tab chain, opened and closed by keys.
    let picker = *seen
        .iter()
        .find(|&&f| kind_at(&g, f as usize) == "colorpicker")
        .expect("setup: no colour picker in the Tab chain");
    g.step("Action:Focus:chain", "colorpicker", |g| g.post(Event::Action { node: picker, action: Action::Focus }));
    let opened = g.step("Key:Enter:overlay", "colorpicker", |g| {
        g.s.host.input.focus_visible = true;
        g.post(Event::Key { key: Key::Enter, down: true });
        g.post(Event::Key { key: Key::Enter, down: false });
    });
    let overlays = g.s.host.open_overlays();
    println!("  overlay over a focused control: {overlays} open, {} px changed (bound >= 1 overlay)", opened.changed);
    assert!(overlays >= 1, "setup: Enter on the focused picker opened no overlay");
    g.step("Key:Escape:overlay", "colorpicker", |g| {
        g.post(Event::Key { key: Key::Escape, down: true });
        g.post(Event::Key { key: Key::Escape, down: false });
    });
    assert_eq!(g.s.host.open_overlays(), 0, "setup: Escape left the picker's popup open");
    // (c): the palette under a visible ring.
    let focus = g.s.host.input.focus;
    let dark = g.step("palette", "colorpicker", |g| g.s.host.set_palette(fulgurite::style::Palette::DARK));
    println!("  palette under focus {focus:?}, visible {}: {} px changed", g.s.host.input.focus_visible, dark.changed);
    assert!(focus.is_some() && g.s.host.input.focus_visible, "setup: no visible focus under the palette step");
    // A wheel over a scroller that has somewhere to go: the catalogue's
    // holds one line, so only the extra fixture's moves a thumb.
    let mut x = extra_gate(scale);
    let i = (0..<Extra as Widget>::NODE_COUNT).find(|&i| kind_at(&x, i) == "scrollview").expect("the extra fixture holds a scroller");
    let (sx, sy) = x.centre(i).expect("the scroller has a box");
    let content = x.s.host.states[i + 1];
    let before = content.pos.y;
    x.step("Scroll:overflowing", "scrollview", |g| {
        g.post(Event::PointerMove { x: sx, y: sy });
        g.post(Event::Scroll { x: sx, y: sy, dx: Pan::ZERO, dy: -40.0 });
    });
    let moved = x.s.host.states[i + 1].pos.y - before;
    println!("  wheel over an overflowing scroller: its content moved {moved} px (bound != 0)");
    assert!(moved != 0.0, "setup: the wheel did not scroll the extra fixture's scroller");
    let mut misses = std::mem::take(&mut g.misses);
    merge(&mut misses, std::mem::take(&mut x.misses));
    let bad = verdict("(b)/(c) chain", scale, &misses);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

const CHUNKS: usize = 4;

/// Every [`KNOWN`] entry names a step the gate takes, a kind one of its
/// fixtures holds, a scale it runs at and a finding: a typo would
/// otherwise excuse nothing and fail nowhere.
#[test]
fn known_entries_name_real_steps() {
    let steps = step_names();
    let kinds: BTreeSet<&str> = Gate::new(catalogue_app(), 1.0, HEIGHT)
        .kinds()
        .into_iter()
        .chain(extra_gate(1.0).kinds())
        .map(|(k, _)| k)
        .collect();
    println!("damage-covers KNOWN: {} entries over {} step names and {} kinds", KNOWN.len(), steps.len(), kinds.len());
    for (step, kind, scales, id) in KNOWN {
        assert!(steps.contains(*step), "KNOWN ({step}, {kind}): no step is named {step:?}");
        assert!(kinds.contains(kind), "KNOWN ({step}, {kind}): no fixture holds a {kind:?}");
        assert!((1..=3).contains(scales), "KNOWN ({step}, {kind}): scales {scales} is not 1, 2 or 3");
        assert!(id.starts_with("R-n-"), "KNOWN ({step}, {kind}): {id:?} names no finding");
    }
}

#[test]
fn properties_scale_1_a() {
    properties_at(1.0, 0, CHUNKS);
}
#[test]
fn properties_scale_1_b() {
    properties_at(1.0, 1, CHUNKS);
}
#[test]
fn properties_scale_1_c() {
    properties_at(1.0, 2, CHUNKS);
}
#[test]
fn properties_scale_1_d() {
    properties_at(1.0, 3, CHUNKS);
}
#[test]
fn properties_scale_2_a() {
    properties_at(2.0, 0, CHUNKS);
}
#[test]
fn properties_scale_2_b() {
    properties_at(2.0, 1, CHUNKS);
}
#[test]
fn properties_scale_2_c() {
    properties_at(2.0, 2, CHUNKS);
}
#[test]
fn properties_scale_2_d() {
    properties_at(2.0, 3, CHUNKS);
}
#[test]
fn events_scale_1_a() {
    events_at(1.0, 0, 2);
}
#[test]
fn events_scale_1_b() {
    events_at(1.0, 1, 2);
}
#[test]
fn events_scale_2_a() {
    events_at(2.0, 0, 2);
}
#[test]
fn events_scale_2_b() {
    events_at(2.0, 1, 2);
}
#[test]
fn chain_scale_1() {
    chain_at(1.0);
}
#[test]
fn chain_scale_2() {
    chain_at(2.0);
}


