//! **The navigation keys each focusable kind owns, as data** — M97/T97.4
//! (`docs/plan-review-fixes-a24949d4.md`, R-k-widgets-other-1,
//! R-k-widgets-other-2, R-k-gates-1).
//!
//! One row per focusable kind of the catalogue, closed (`open: false`)
//! and, where a key or its application opens it, open. A row names the
//! keys its rustdoc documents the kind as **taking** (some press of the
//! kind consumes each), the arrows it **holds** without acting on them
//! (`Node::owns_arrows`: an arrow on a single-line field moves nothing and
//! still never leaves it), and where that is written. A kind that takes
//! no navigation key has a row with both lists empty and the reason.
//!
//! Read by `event_matrix.rs`'s key-ownership column, which walks every
//! focusable node through the arrows and the page keys and holds the
//! table both ways (a key in a row that no press consumed is red, and so
//! is a key some press consumed that is not in its row), and by
//! `boundary_keys.rs`, which judges every page key a row lists at both
//! ends whether or not a press consumed it. The M27 drive inventories
//! (`scripts/drive/widgets/*.py`) are not this source: they are Python a
//! Rust test cannot read, and they drive no page key on a `DataGrid` at
//! all, which is the blind spot R-k-gates-1 names.
use fulgurite::event::Key;
use Key::{Down, End, Home, Left, PageDown, PageUp, Right, Up};

/// One kind, in one state.
pub struct Row {
    /// `Node::kind_name`.
    pub kind: &'static str,
    /// With what it opens open (a list, a pad) rather than closed.
    pub open: bool,
    /// The keys it acts on: each consumed by some press, never leaving.
    pub takes: &'static [Key],
    /// The arrows it holds without acting on them: never leaving.
    pub holds: &'static [Key],
    /// Where the keys are documented, or why it takes none.
    pub doc: &'static str,
}

const ALL: &[Key] = &[Up, Down, Left, Right, Home, End, PageUp, PageDown];
const NONE: &[Key] = &[];
/// A control whose arrows are its group's: the pass moves focus through
/// the parent's focusable children (`pass.rs`, "Arrows move focus within
/// the current group", T15.6), and the page keys are an enclosing
/// scroller's.
const GROUP: &str = "takes no navigation key: its arrows walk its group (pass.rs, T15.6), its page keys are a scroller's";

const fn r(kind: &'static str, open: bool, takes: &'static [Key], holds: &'static [Key], doc: &'static str) -> Row {
    Row { kind, open, takes, holds, doc }
}

pub const KEY_ROWS: &[Row] = &[
    r("button", false, NONE, NONE, GROUP),
    r("checkbox", false, NONE, NONE, GROUP),
    r("switch", false, NONE, NONE, GROUP),
    r("radio", false, NONE, NONE, "a radio's arrows move the selection by moving focus through its group (toggle.rs, M57/B13)"),
    r("collapsible", false, NONE, NONE, GROUP),
    r("chip", false, NONE, NONE, GROUP),
    r("selectable", false, NONE, NONE, "takes no plain navigation key: its arrows walk its group (pass.rs, T15.6), its page keys are a scroller's; Shift with the arrows, Home and End extends its selection (selectable.rs, M98/T98.20), which the reach column holds"),
    // A closable toast's × (M97/T97.7): Enter and Space close it.
    r("toast-close", false, NONE, NONE, GROUP),
    r("slider", false, ALL, NONE, "slider.rs: arrows move the value, the page keys by a tenth, Home and End to the ends"),
    r("rangeslider", false, ALL, NONE, "range.rs: arrows move the focused handle, the page keys by a tenth, Home and End to the ends"),
    r("videotrack", false, ALL, NONE, "video.rs: arrows seek by a step, the page keys by ten, Home and End to the ends"),
    r("numberinput", false, ALL, NONE, "field.rs: Left and Right move the caret, Up and Down step, the page keys by ten; input.rs: Home and End"),
    // Kind `textinput` is the `TextInput` and the choosers' field
    // (`#chooser-trigger`): Up and Down open a chooser's list.
    r("textinput", false, ALL, NONE, "input.rs: Left, Right, Home, End move the caret, PageUp and PageDown are consumed (M95/T95.4), Up and Down held; choose.rs: Up and Down open the list"),
    r("textinput", true, ALL, NONE, "choose.rs: Up and Down move the highlight, Home and End to the first and last row; input.rs: the rest edit"),
    r("searchinput", false, &[Left, Right, Home, End, PageUp, PageDown], &[Up, Down], "input.rs (the field it wraps): the caret keys, the page keys consumed (M95/T95.4); single-line, so Up and Down are held"),
    r("textarea", false, ALL, NONE, "textarea.rs: arrows move the caret on two axes, Home and End to the line's ends, the page keys by the lines shown"),
    r("menubar", false, &[Left, Right, Home, End, Down], &[Up], "menu.rs: Left, Right, Home and End move the roving title (M44/T44.1), Down opens its menu"),
    r("commandlist", true, &[Up, Down, Home, End, Left, Right], NONE, "menu.rs: Up, Down, Home and End walk the rows (M44/T44.1); in a menu bar Left and Right move to the neighbouring title's menu"),
    r("optionlist", true, &[Up, Down, Home, End], &[Left, Right], "choose.rs: Up and Down move the highlight, Home and End to the first and last shown row; it owns the arrows (M44/T44.1)"),
    r("repeat", true, &[Up, Down, Home, End, PageUp, PageDown], &[Left, Right], "select.rs: open, Up, Down, Home, End and the page keys move the list's active row; repeat.rs: it owns the arrows (M44/T44.1)"),
    r("colorpicker", false, &[Down], &[Up, Left, Right], "pick.rs: Down opens the pad; the arrows walk its grid, so they never leave the trigger (M44/T44.10)"),
    r("datepicker", false, &[Down], &[Up, Left, Right], "pick.rs: Down opens the month; the arrows walk its grid, so they never leave the trigger (M44/T44.10)"),
    r("timepicker", false, &[Down], &[Up, Left, Right], "pick.rs: Down opens the clock; the arrows walk its grid, so they never leave the trigger (M44/T44.10)"),
    r("filepicker", false, &[Down], &[Up, Left, Right], "pick.rs: Down opens the list; the arrows walk it, so they never leave the trigger (M44/T44.10)"),
    r("colorpicker", true, &[Up, Down, Left, Right, Home, End], NONE, "pick.rs: Left and Right move one cell, Up and Down one row, Home and End to the ends"),
    r("datepicker", true, ALL, NONE, "pick.rs: the arrows move a day or a week, Home and End to the month's ends, PageUp and PageDown a month"),
    r("timepicker", true, &[Up, Down, Left, Right, Home, End], NONE, "pick.rs: Left and Right move one cell, Up and Down one row, Home and End to the ends"),
    // The catalogue's file list is empty: it lights nothing, and an empty
    // list declines Home and End (choose.rs, M96/T96.3), so only the
    // trigger's hold on the arrows is judged.
    r("filepicker", true, NONE, &[Up, Down, Left, Right], "pick.rs: the arrows walk the list, so they never leave the trigger (M44/T44.10); empty, Home and End decline (M96/T96.3)"),
    r("splitpane", false, &[Left, Right], &[Up, Down], "split.rs: arrows move the divider, so they never leave this control (M44/T44.1)"),
    r("panegrid", false, &[Left, Right], &[Up, Down], "split.rs: arrows move a divider, so they never leave this control (M44/T44.1)"),
    r("tabs", false, &[Up, Down, Left, Right, Home, End], NONE, "nav.rs: the arrows move the selection, Home and End to the ends (M96/T96.3)"),
    r("bottomnav", false, &[Up, Down, Left, Right, Home, End], NONE, "nav.rs: the arrows move the selection, Home and End to the ends (M96/T96.3)"),
    r("navigationrail", false, &[Up, Down, Left, Right, Home, End], NONE, "nav.rs: the arrows move the selection, Home and End to the ends (M96/T96.3)"),
    r("pagination", false, &[Left, Right, Home, End], &[Up, Down], "data.rs: arrows move the page, so they never leave this control (M44/T44.1)"),
    r("tree", false, &[Up, Down, Left, Right, Home, End], NONE, "data.rs: Up and Down move the lit row, Home and End to the ends, Right opens or steps in, Left closes or steps out (M44/T44.10)"),
    r("datagrid", false, ALL, NONE, "grid.rs: a press makes a cell active; so do the arrows, Home/End, Ctrl+Home/End and PageUp/PageDown"),
    r("markdown", false, &[Up, Down], &[Left, Right], "rich.rs: Up and Down walk a LinkedMarkdown's links, so the arrows never move focus off it"),
];

/// The row for `kind` in its state.
pub fn row(kind: &str, open: bool) -> Option<&'static Row> {
    KEY_ROWS.iter().find(|r| r.kind == kind && r.open == open)
}
