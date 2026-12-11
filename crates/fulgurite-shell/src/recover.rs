//! **A panic shows where it happened, and the host survives it** —
//! M36/T36.1 (`docs/plan-panic-recovery.md`).
//!
//! **Linked** where the window crate decides — debug builds, and release
//! builds with its `reload` feature (plan rule 3, as amended by M52/T52.7:
//! a shipped application should crash where a crash reporter can see it,
//! and should not carry recovery it cannot run). The decision reaches the
//! session as a type, `session::RecoverPolicy`, so under `Crashing` every
//! guarded arm and every function here is compiled away; until M52 it was
//! a runtime field and all of this was linked into every release window
//! (`just release-window-shape`). The decision is the window crate's, not this
//! crate's, because the workspace's dev profile builds this crate with
//! `debug-assertions = false` for speed: a `cfg(debug_assertions)` here
//! was false in every debug build, which is how the first version made
//! recovery absent from exactly the builds it was for. A headless caller
//! opts in by calling `Host::guard`.
//!
//! # A hook for the location, a catch for control
//!
//! `std::panic::set_hook` is the only place `PanicHookInfo::location()`
//! exists, and the payload `catch_unwind` returns has no location in it.
//! So [`install`](crate::recover::install) sets a hook that **records** — message, location and a
//! backtrace — into a thread-local and then calls the previous hook, so
//! stderr still gets the ordinary report; and [`Host::guard`](crate::Host::guard)
//! **catches**, turns the record into a [`PanicReport`](crate::recover::PanicReport), and restores
//! the host. The guard clears the record before it runs, as hot_ice
//! does, so the stale record of a job panic M28's spawner already caught
//! cannot be reported as the frame's.
//!
//! Chaining the previous hook is safe here and was not in hot_ice: this
//! crate never unloads a library, so the previous hook cannot belong to
//! one.
// Writes to a `String` and a thread-local's `try_with` answer a `Result`
// nobody can act on; this module dispatches nothing, so the crate's
// `let_underscore_must_use` deny (M97/T97.9) is not for it.
#![allow(clippy::let_underscore_must_use)]

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

/// What a caught panic said, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
// bound: a value, made once per panic and dropped when the screen clears
pub struct PanicReport {
    pub message: String,
    /// `file:line:column` as the panic reported it, or `None` when the
    /// hook had been replaced (see [`PanicReport::note`]).
    pub location: Option<(String, u32, u32)>,
    /// The nearest frame in the **application's** code, from the
    /// backtrace — the line to open when `location` is inside the
    /// framework. `None` without debug info, or with no source root set.
    pub app_frame: Option<(String, u32)>,
    /// Why something is missing, in words for the screen.
    pub note: Option<&'static str>,
}

// bound: a value, made once per panic and dropped when the screen clears
struct Captured {
    message: String,
    location: Option<(String, u32, u32)>,
    backtrace: String,
}

thread_local! {
    static LAST: RefCell<Option<Captured>> = const { RefCell::new(None) };
}

static INSTALLED: AtomicBool = AtomicBool::new(false);

/// Install the recording hook, once per process (and again after a
/// caught panic finds it replaced). Idempotent.
pub fn install() {
    if INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = match info.payload().downcast_ref::<&str>() {
            Some(s) => (*s).to_string(),
            None => match info.payload().downcast_ref::<String>() {
                Some(s) => s.clone(),
                None => "(a panic with a non-string payload)".to_string(),
            },
        };
        let location = info.location().map(|l| (l.file().to_string(), l.line(), l.column()));
        let backtrace = format!("{}", std::backtrace::Backtrace::force_capture());
        let _ = LAST.try_with(|c| *c.borrow_mut() = Some(Captured { message, location, backtrace }));
        prev(info);
    }));
}

/// Install again, chaining whatever hook is current — after a caught
/// panic found no record, which means someone replaced this hook.
fn reinstall() {
    INSTALLED.store(false, Ordering::SeqCst);
    install();
}

/// Forget any record — the guard's first act.
pub(crate) fn clear() {
    let _ = LAST.try_with(|c| c.borrow_mut().take());
}

/// Turn the last record into a report. `root` is the application's
/// source directory, relative to where it was built (e.g.
/// `fixtures/panic-app`), used to find the application frame.
pub(crate) fn report(payload: &(dyn std::any::Any + Send), root: Option<&str>) -> PanicReport {
    let captured = LAST.try_with(|c| c.borrow_mut().take()).ok().flatten();
    let Some(c) = captured else {
        // The hook did not record: it has been replaced. Say so rather
        // than show a blank line, and put it back for next time.
        reinstall();
        let message = match payload.downcast_ref::<&str>() {
            Some(s) => (*s).to_string(),
            None => payload.downcast_ref::<String>().cloned().unwrap_or_default(),
        };
        return PanicReport {
            message,
            location: None,
            app_frame: None,
            note: Some("location unavailable — the panic hook was replaced"),
        };
    };
    let app_frame = root.and_then(|r| app_frame(&c.backtrace, r));
    // Only worth saying when the location is *not* already the
    // application's — then the missing frame is the one a person needs.
    let in_app = |f: &str| root.is_some_and(|r| spelled_under(f, r));
    let note = match (&app_frame, &c.location) {
        (None, Some((f, _, _))) if root.is_some() && !in_app(f) => {
            Some("no application frame in the backtrace — built without debug info?")
        }
        _ => None,
    };
    PanicReport { message: c.message, location: c.location, app_frame, note }
}

/// The first backtrace frame whose source lies under `root`. The
/// rendering prints `at <path>:<line>:<col>` under each symbol, and the
/// path is absolute **or relative to the current directory** — `./src/
/// lib.rs` from inside the package, which is where `cargo test` runs a
/// test. The first version matched the raw path and found nothing from a
/// test, so a relative path is resolved against the current directory
/// before `<root>/src/` is looked for in it.
///
/// **The root `.`** — a package at its own workspace root (M91/T91.39) —
/// is the current directory: `<cwd>/src/` is looked for, since a bare
/// `/src/` would match every crate's sources, and the frame is reported
/// as the compiler spells it, `src/…`.
fn app_frame(backtrace: &str, root: &str) -> Option<(String, u32)> {
    let cwd = std::env::current_dir().ok();
    let (needle, skip) = if root == "." {
        let base = cwd.as_ref()?.to_string_lossy().trim_end_matches('/').to_string();
        // Report from `src/`, past the directory and its slash.
        let skip = base.len() + 1;
        (format!("{base}/src/"), skip)
    } else {
        (format!("{}/src/", root.trim_end_matches('/')), 0)
    };
    // line-break: `std`'s backtrace text, one frame line per `\n`, never a user's text.
    for line in backtrace.lines() {
        let Some(raw) = line.trim().strip_prefix("at ") else { continue };
        let resolved;
        let at = if raw.starts_with('/') {
            raw
        } else {
            let Some(cwd) = &cwd else { continue };
            resolved = cwd.join(raw.trim_start_matches("./")).to_string_lossy().into_owned();
            resolved.as_str()
        };
        let Some(k) = at.find(&needle) else { continue };
        let rel = &at[k + skip..];
        let mut parts = rel.rsplitn(3, ':');
        let _col = parts.next();
        let line_no = parts.next().and_then(|n| n.parse().ok());
        let file = parts.next();
        if let (Some(f), Some(n)) = (file, line_no) {
            return Some((f.to_string(), n));
        }
    }
    None
}

/// Whether `file`, as the compiler spells it, lies under the source
/// root `root` — `src/…` for the root `.` (M91/T91.39).
fn spelled_under(file: &str, root: &str) -> bool {
    if root == "." {
        file.starts_with("src/")
    } else {
        file.starts_with(root)
    }
}

// ---- the screen — M36/T36.2 -----------------------------------------

use fulgurite::cx::TextMeasure;
use fulgurite::display::{Color, DisplayList};

/// The screen's background: a dark slate, so it cannot be mistaken for
/// an application's own frame.
pub const PAGE: Color = Color(0x1b, 0x1f, 0x2a, 0xff);
/// The title — "the application panicked" — in a light red.
pub const TITLE: Color = Color(0xff, 0x9e, 0x96, 0xff);
/// The message and the location.
pub const BODY: Color = Color(0xe8, 0xea, 0xed, 0xff);
/// The hint.
pub const DIM: Color = Color(0xb4, 0xbc, 0xc8, 0xff);

const MARGIN: f32 = 24.0;
const TITLE_PX: f32 = 22.0;
const BODY_PX: f32 = 15.0;

/// **The panic screen, as a display list** — M36/T36.2
/// (`docs/plan-panic-recovery.md` §2.3).
///
/// A display list and not a widget tree, deliberately: a tree would go
/// through the layout, text measurement and paint that may have just
/// panicked. The lines are fixed — a title, the message wrapped to the
/// window's width, the location (or why there is none), the application
/// frame when the location is inside the framework, and the hint. The
/// width is measured with `measure`, the same measurer the frame uses.
///
/// **A long message is cut, and never pushes the location and the hint
/// below the window** (M97/T97.28, R-k-shell-5, Q10): the lines after the
/// message are laid out first and the message gets the height they leave,
/// with a last line saying how many of its own lines are not shown.
///
/// **A window too short for every fixed line gives way in a fixed order**
/// (M98/T98.32, R-m-shell-2, Q12): the title, the location, the "… N more
/// lines" marker (shown even when no line of the message fits beside
/// it), the hint, then the application frame and the note. Each is shown
/// whole while it fits between the margins or left out whole, and the
/// message's own lines fill what is left in front of the marker; nothing is
/// drawn past the window's edge, so on a window shorter than its margins
/// and the title nothing is drawn at all. The first version kept the
/// fixed lines whatever the height, so the message went with no marker
/// and the hint ran below the window (`tests/failure_screen.rs`). It used to
/// wrap and emit every line of the message, so what an `assert_eq!` on
/// two 20,000-element vectors prints was thousands of commands at
/// 800 × 600, where about 26 lines fit, and the location and the hint
/// were the last two (`docs/results-costs-m97d.md`, T97.28). **The message is
/// wrapped only as far as it is shown**, so the cost of a frame follows
/// the window, not the message. A message that fits is laid out exactly as
/// before. The screen reader's tree (`failure_tree`) keeps the whole
/// message.
///
/// **`width` and `height` are the surface's physical pixels, and `scale`
/// its display scale** (M95/T95.1, R-i-shell-2): the list goes straight
/// into the host's, which is physical (`Host::show`), so every size here
/// — margin, text, line height, the wrap width — is its logical value
/// times `scale`. Unscaled, a 2× display read the title at 11 logical px
/// and the message at 7.5 (`tests/failure_scale.rs`).
pub fn failure_frame(
    r: &PanicReport,
    width: u32,
    height: u32,
    scale: f32,
    measure: &mut dyn TextMeasure,
) -> DisplayList {
    let mut out = DisplayList::new();
    let (w, h) = (width as f32, height as f32);
    let k = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let margin = MARGIN * k;
    out.rect([0.0, 0.0, w, h], PAGE);
    let avail = (w - 2.0 * margin).max(1.0);
    let style = |kind: Line| match kind {
        Line::Title => (TITLE_PX * k, 700.0, TITLE),
        Line::Message | Line::Location | Line::Detail => (BODY_PX * k, 400.0, BODY),
        Line::Note | Line::Hint => (BODY_PX * k, 400.0, DIM),
    };
    // A gap before each group: the message, the location, the hint.
    let gap = |kind: Line| if matches!(kind, Line::Message | Line::Location | Line::Hint) { BODY_PX * k * 0.6 } else { 0.0 };
    // **Every line wraps, the title too.** The first version wrapped
    // only the message, and at 260 px the 22 px title ran 288 px wide —
    // the viewport assertion found it. Every line but the message is
    // wrapped whole, first, so the message knows the height they need.
    let mut wrapped: Vec<(Vec<String>, Line)> = Vec::new();
    let mut message = None;
    for (text, kind) in lines(r) {
        if kind == Line::Message {
            message = Some((text, wrapped.len()));
            wrapped.push((Vec::new(), kind));
        } else {
            let (px, _, _) = style(kind);
            wrapped.push((wrap(&text, avail, px, measure), kind));
        }
    }
    let body_lh = BODY_PX * k * 1.4;
    let budget = h - 2.0 * margin;
    let group_h = |ls: &[String], kind: Line| gap(kind) + ls.len() as f32 * style(kind).0 * 1.4;
    let fixed: f32 = wrapped.iter().filter(|(_, kind)| *kind != Line::Message).map(|(ls, kind)| group_h(ls, *kind)).sum();
    let mut keep = vec![true; wrapped.len()];
    if let Some((text, at)) = message {
        // Everything first: a message that fits, with every other line,
        // is laid out exactly as before.
        let left = budget - fixed - gap(Line::Message);
        let room = if left >= 0.0 { (left / body_lh).floor() as usize } else { 0 };
        let (all, rest) = if left >= 0.0 { wrap_at_most(&text, avail, BODY_PX * k, measure, room) } else { (Vec::new(), Some(0)) };
        if rest.is_none() {
            wrapped[at].0 = all;
        } else {
            // **The priority order** (M98/T98.32, R-m-shell-2, Q12): the
            // title, the location, the marker, the hint, then the
            // application frame and the note; each is taken whole while it
            // fits, and the message's own lines fill what is left in front
            // of the marker.
            let mut rem = budget;
            keep.iter_mut().for_each(|k| *k = false);
            let mut marker = false;
            for want in [Some(Line::Title), Some(Line::Location), None, Some(Line::Hint), Some(Line::Detail), Some(Line::Note)] {
                match want {
                    None => {
                        let need = gap(Line::Message) + body_lh;
                        if need <= rem {
                            rem -= need;
                            marker = true;
                        }
                    }
                    Some(kind) => {
                        for (i, (ls, kd)) in wrapped.iter().enumerate() {
                            let need = group_h(ls, *kd);
                            if *kd == kind && need <= rem {
                                rem -= need;
                                keep[i] = true;
                            }
                        }
                    }
                }
            }
            if marker {
                keep[at] = true;
                let room = 1 + (rem / body_lh).floor() as usize;
                let (whole, rest) = wrap_at_most(&text, avail, BODY_PX * k, measure, room);
                if rest.is_none() {
                    keep[at] = !whole.is_empty();
                    wrapped[at].0 = whole;
                } else {
                    // The marker says what is not shown, so the cut is never
                    // silent: the message's own lines from the one the cut
                    // is in, counted, not wrapped. Wrapped again one line
                    // shorter, so the cut is where the shown lines end.
                    let (mut shown, rest) = wrap_at_most(&text, avail, BODY_PX * k, measure, room - 1);
                    let more = paragraphs(&text).count() - rest.unwrap_or(0);
                    shown.push(format!("… {more} more line{}", if more == 1 { "" } else { "s" }));
                    wrapped[at].0 = shown;
                }
            }
        }
    }
    let mut y = margin;
    for ((ls, kind), kept) in wrapped.into_iter().zip(keep) {
        if !kept {
            continue;
        }
        y += gap(kind);
        let (px, weight, color) = style(kind);
        let lh = px * 1.4;
        for l in ls {
            out.text_weighted([margin, y, margin + avail, y + lh], &l, px, weight, color);
            y += lh;
        }
    }
    out
}

/// One line of the screen, by what it says.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    Title,
    Message,
    Location,
    /// The application frame, under the location with no gap.
    Detail,
    /// The hook-replaced note, under the location with no gap.
    Note,
    Hint,
}

/// **What the screen says, unwrapped** — one list for both the pixels
/// (`failure_frame`) and the screen reader (`failure_tree`), so the
/// two cannot say different things (M91/T91.86).
fn lines(r: &PanicReport) -> Vec<(String, Line)> {
    let mut v = vec![("The application panicked".to_string(), Line::Title), (r.message.clone(), Line::Message)];
    let at = match (&r.location, r.note) {
        (Some((f, l, c)), _) => format!("at {f}:{l}:{c}"),
        (None, Some(note)) => note.to_string(),
        (None, None) => "location unavailable".to_string(),
    };
    v.push((at, Line::Location));
    if let Some((f, n)) = &r.app_frame {
        let same = r.location.as_ref().is_some_and(|(lf, ll, _)| lf == f && ll == n);
        if !same {
            v.push((format!("in your code: {f}:{n}"), Line::Detail));
        }
    }
    if let (Some(note), Some(_)) = (r.note, &r.location) {
        v.push((note.to_string(), Line::Note));
    }
    v.push(("Press R to retry".to_string(), Line::Hint));
    v
}

/// **The panic screen, as a screen reader is told it** — M91/T91.86
/// (R-close-8, `docs/plan-panic-recovery.md` §2.2).
///
/// Until T91.86 a failed session kept publishing the application's tree
/// from the frame last laid out: controls that were not on screen and
/// could not be reached, and no word that anything had failed. This is
/// the screen's own: a `Window` node named `title`, holding one `Label`
/// per line [`failure_frame`] draws (the title, the message, the
/// location, the retry hint), in that order, focus on the window. Ids
/// sit just above [`fulgurite::observe::WINDOW_NODE`], outside the
/// table's and the synthesised instances' id spaces.
#[cfg(feature = "a11y")]
pub fn failure_tree(r: &PanicReport, title: &str) -> fulgurite::observe::accesskit::TreeUpdate {
    use fulgurite::observe::accesskit::{Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
    use fulgurite::observe::WINDOW_NODE;
    let mut window = Node::new(Role::Window);
    window.set_label(title);
    let mut nodes = Vec::new();
    for (k, (text, _)) in lines(r).into_iter().enumerate() {
        let id = NodeId(WINDOW_NODE.0 + 1 + k as u64);
        let mut n = Node::new(Role::Label);
        n.set_value(text);
        window.push_child(id);
        nodes.push((id, n));
    }
    nodes.push((WINDOW_NODE, window));
    TreeUpdate { nodes, tree: Some(TreeInfo::new(WINDOW_NODE)), tree_id: TreeId::ROOT, focus: WINDOW_NODE }
}

/// **`text`'s lines, broken where every measurer breaks one** — M100/T100.8
/// (R-o-close-9): at each character [`fulgurite::text::ends_line`] names,
/// `\r\n` once, and like `str::lines` no empty line after a final break.
/// [`wrap`] read `str::lines`, which breaks at `\n` alone, so a message
/// holding a U+2028 was one wrapped line that the painter then broke in
/// two, drawn over the line below it.
pub fn paragraphs(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = Some(text);
    core::iter::from_fn(move || {
        let s = rest?;
        if s.is_empty() {
            rest = None;
            return None;
        }
        let mut chars = s.char_indices().peekable();
        // line-break: the predicate decides the break; `'\r'` and `'\n'` only pair a CRLF into one.
        while let Some((i, c)) = chars.next() {
            if fulgurite::text::ends_line(c) {
                let mut end = i + c.len_utf8();
                if c == '\r' && chars.peek().is_some_and(|&(_, n)| n == '\n') {
                    end += 1;
                }
                rest = Some(&s[end..]);
                return Some(&s[..i]);
            }
        }
        rest = None;
        Some(s)
    })
}

/// Greedy word wrap to `avail` px; a word wider than a line is broken by
/// characters, so nothing runs past the edge. A line of the text is one of
/// [`paragraphs`].
pub fn wrap(text: &str, avail: f32, px: f32, m: &mut dyn TextMeasure) -> Vec<String> {
    wrap_at_most(text, avail, px, m, usize::MAX).0
}

/// [`wrap`], **stopping after `max` lines** — M97/T97.28 (R-k-shell-5):
/// the lines, and when the text did not end within them, the index (in
/// [`paragraphs`]) of the line of the text the next wrapped line would
/// start in. Nothing past that point is measured, so a message far longer
/// than a window costs what the window shows.
pub fn wrap_at_most(text: &str, avail: f32, px: f32, m: &mut dyn TextMeasure, max: usize) -> (Vec<String>, Option<usize>) {
    let fits = |m: &mut dyn TextMeasure, s: &str| m.measure(s, px, f32::INFINITY).w <= avail;
    let mut lines = Vec::new();
    for (p, para) in paragraphs(text).enumerate() {
        if lines.len() >= max {
            return (lines, Some(p));
        }
        let mut cur = String::new();
        for word in para.split(' ') {
            let candidate = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if fits(m, &candidate) {
                cur = candidate;
                continue;
            }
            if !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                if lines.len() >= max {
                    return (lines, Some(p));
                }
            }
            // The word alone: split it by characters if it is too wide.
            let mut piece = String::new();
            for ch in word.chars() {
                piece.push(ch);
                if !fits(m, &piece) {
                    piece.pop();
                    // take: the panic screen wraps its message once per failure; a line it hands on is kept, not a buffer a frame reuses
                    lines.push(std::mem::take(&mut piece));
                    if lines.len() >= max {
                        return (lines, Some(p));
                    }
                    piece.push(ch);
                }
            }
            cur = piece;
        }
        lines.push(cur);
    }
    (lines, None)
}

#[cfg(test)]
mod root_tests {
    use super::{app_frame, spelled_under};

    /// **M91/T91.39**: the root `.` finds the application's frame under
    /// the current directory, and only there — a framework frame beside
    /// it, also under some `/src/`, is not the application's.
    #[test]
    fn the_root_dot_is_the_current_directory() {
        let cwd = std::env::current_dir().expect("a current directory");
        let cwd = cwd.to_string_lossy();
        let trace = format!(
            "   3: fulgurite::pass::layout\n             at {cwd}/crates/fulgurite/src/pass.rs:10:5\n\
             \x20  4: myapp::main\n             at {cwd}/src/main.rs:12:9\n"
        );
        let got = app_frame(&trace, ".");
        println!("root \".\": app frame {got:?} (want Some((\"src/main.rs\", 12)))");
        assert_eq!(got, Some(("src/main.rs".to_string(), 12)));
        assert!(spelled_under("src/main.rs", "."), "src/main.rs is the root package's");
        assert!(!spelled_under("crates/fulgurite/src/pass.rs", "."), "a member's file is not");
        // Accept: a named root is unchanged.
        let named = app_frame(&trace, "crates/fulgurite");
        assert_eq!(named, Some(("crates/fulgurite/src/pass.rs".to_string(), 10)));
        assert!(spelled_under("fixtures/panic-app/src/main.rs", "fixtures/panic-app"));
    }
}
