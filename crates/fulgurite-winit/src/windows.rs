//! One window's state — M89/T89.1 (`docs/plan-windows.md`).
//!
//! **`Win` is shared state plus a `Vec<WindowSlot>`.** Everything a
//! window owns — its session, its winit window and renderer, its images,
//! its pointer and modifiers, its frame clock and deadline, its present
//! bookkeeping, its accessibility adapter and its render face — lives in
//! a [`WindowSlot`]; what the process has one of — the clipboard, the
//! reload state, the journal switch, `app.quit`, the frame report, the
//! proxy and the primary program's `Config` — stays on `Win`. A window
//! event finds its slot by `WindowId`, a worker's wake by the slot's key
//! ([`crate::UserEvent::Wake`] carries it, and [`crate::ProxyWaker`] is
//! built with it), so a wake asks *its own* window for a frame.
//!
//! **A `Vec` and a linear scan rather than a map**, the reasoning the
//! deleted `Panes` carried: an application with enough windows for a
//! hash to pay for itself is not one this is written for, and a `Vec`
//! keeps the common case — one window — to one comparison.
//!
//! **Why `Pane` and `Panes` were deleted rather than reused** (review A27):
//! a `Pane<A>` held a loader-side `Host<A>`, and M37 moved the host
//! behind [`Session`] because loader code cannot be reloaded
//! (`fulgurite_shell::session`'s module doc). A slot holds a
//! `Box<dyn Session>`, which is strategy-free and may live in a hot
//! library; the strategy is the session's type parameter, chosen by the
//! program (`tests/inval_param.rs`).
//!
//! **A key, never a winit type, names a window outside this crate**
//! (D1 move d, P21): keys are `u32`s from 1, never reused in a process;
//! key 0 is reserved for a daemon's windowless session (T89.6). At T89.1
//! there is exactly one slot, key 1, and a one-window program behaves as
//! it did; routing by id is observable only with two windows (T89.3's
//! XTest click).
//!
//! **More than one since M89/T89.3**: a `Request::OpenWindow` drained from
//! any slot's session pushes a slot for the window program it names, keyed
//! by the next unused key, and creates its window inside the same drain;
//! a closed window's slot is removed. Closing the primary (key 1) of a
//! program that is not a daemon ends the process (`docs/plan-windows.md`,
//! "Closing a window and quitting are different").
//!
//! **A daemon's slot 0 is windowless** (M89/T89.6): `daemon(boot)` opens
//! no window, so its session sits in a slot with key [`WINDOWLESS`] and no
//! window, renderer or adapter, pumped by its deadline and its waker rather
//! than by redraws; its table's windows take keys from 1, and closing the
//! last of them ends nothing.

use std::sync::Arc;
use std::time::Instant;

use fulgurite_shell::session::Session;
use fulgurite_shell::fonts::Fonts;
use winit::window::Window;

use crate::{translate, Backend};

/// The primary window's key: the program's own window (program 0).
pub const PRIMARY: u32 = 1;

/// The key of a daemon's **windowless session** (M89/T89.6): program 0
/// of a `daemon(boot)` program, which opens no window. Its slot has no
/// window, no renderer and no adapter; it is pumped by
/// `Win::step_windowless`, and the agent answers it through a 1×1
/// offscreen screen. Never a window's key.
pub const WINDOWLESS: u32 = 0;

/// **What a platform window is showing, as the slot last set it** —
/// M98/T98.5 (`docs/plan-review-fixes-f0cbf519.md`). Each is a cache: an
/// unchanged frame does not ask the platform again. A field here describes
/// one platform window, not the slot, so it belongs to the window's
/// lifetime.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Shown {
    /// The cursor the window is showing.
    pub(crate) cursor: fulgurite::style::Cursor,
    /// The title the window is showing.
    pub(crate) title: String,
}

impl Default for Shown {
    /// A new platform window's: the default arrow and no title set.
    fn default() -> Self {
        Shown { cursor: fulgurite::style::Cursor::Default, title: String::new() }
    }
}

/// One window and everything that is its own (module doc).
///
/// Fields are the crate's; outside it a slot is named only for its
/// [`key`](Self::key) and its strategy-free [`session`](Self::session).
pub struct WindowSlot {
    /// This window's key (module doc): 1 for the primary.
    pub(crate) key: u32,
    /// The program this window runs: 0 for the program itself, 1 and up
    /// for its window table's entries (M89/T89.3). `app.windows` reports
    /// it (M89/T89.2).
    #[cfg_attr(not(feature = "agent"), allow(dead_code))]
    pub(crate) program: u16,
    /// Who opened this window and with which tag: the opener's key and
    /// its `Request::OpenWindow` tag (M89/T89.3). `None` for the primary.
    /// Closing this window tells the opener, `Answer::WindowClosed`.
    pub(crate) opener: Option<(u32, u64)>,
    /// The window's size in logical pixels, its page and its renderer
    /// preference: the primary's from the program's `Config`, a window
    /// program's from its `WindowSpec` (M89/T89.3).
    pub(crate) spec: (u32, u32, fulgurite::Color, crate::Prefer),
    /// The application this window runs, whichever strategy it chose.
    pub(crate) session: Box<dyn Session>,
    /// `None` until `resumed`; winit owns window creation.
    pub(crate) window: Option<Arc<Window>>,
    /// The renderer, chosen once the window exists — a GPU surface
    /// cannot be made without one, and neither can a softbuffer one.
    pub(crate) backend: Option<Box<dyn Backend>>,
    /// Where `Cmd::Image` gets its pixels: handed to each backend
    /// `resumed` makes and taken back by `suspended` (M47/T47.7).
    pub(crate) images: Option<Box<dyn fulgurite::ImageSource>>,
    /// The fonts this window's renderer draws text with — **the object its
    /// session measures with** (M92/T92.10, `docs/seams-decision.md` §4):
    /// the process's stack for the session's `Session::font_source`, lent
    /// to the session when the slot is made and again after every swap
    /// (`fulgurite_shell::fonts::lend`). Per slot, because each window
    /// program is its own `Program`; two slots whose programs name equal
    /// sources hold one `Arc` (M92/T92.11). `None` is the block stand-in.
    ///
    /// The fonts object and not the fontdue stack since M92/T92.16: the
    /// backend takes a painter from it and the session a measurer.
    pub(crate) font: Option<Arc<dyn Fonts>>,
    /// This window's keyed waker ([`crate::ProxyWaker`]), installed on
    /// its session and on every session a swap puts here.
    pub(crate) waker: Option<Arc<dyn fulgurite::inbox::Waker>>,
    /// Where the pointer is and the modifiers held, kept current under
    /// M36's screen as well (`translate::WindowInput`, M97/T97.8).
    pub(crate) input: translate::WindowInput,
    /// Single/double/triple click counting (T14.3).
    pub(crate) clicks: translate::ClickCounter,
    /// **A theme change that arrived while M36's panic screen was up**,
    /// posted on retry (M95/T95.1, R-i-platform-1,
    /// [`crate::panic_screen::WhileFailed::Hold`]); `true` is dark.
    pub(crate) theme_held: Option<bool>,
    /// **The last desktop theme this slot saw** (M99/T99.16,
    /// R-i-platform-3): from `Window::theme` at open, every `ThemeChanged`,
    /// and one held under M36's screen; `true` is dark. Kept because X11
    /// answers `None` after the open, and a swap tells the new session it
    /// ([`crate::WindowState`]).
    pub(crate) theme: Option<bool>,
    /// **What the platform window is showing, as this slot last told it**
    /// (M98/T98.5): one value, so the mirrors of one platform window
    /// travel together ([`Shown`]).
    pub(crate) shown: Shown,
    /// When this window's last frame was drawn, for its animation tick;
    /// cleared while a panic is shown (M47/T47.1).
    pub(crate) last_frame: Option<Instant>,
    /// When this window's next frame is due without input (M47/T47.1;
    /// `fulgurite::pacing::Next::frame_in` on this loop's clock); the
    /// loop waits on the soonest of every slot's.
    pub(crate) wait: Option<Instant>,
    /// When to poll this window's session next (`Session::poll_ms`,
    /// M91/T91.43, D10): a live `.lss`. **Not part of `wait`**, because a
    /// passed `wait` asks for a frame and a passed poll asks only
    /// `Session::poll`, then a frame if that answers `true` — one wake a
    /// poll on a still window, not two.
    pub(crate) poll_at: Option<Instant>,
    /// Dropped presents in a row (`fulgurite::pacing::present_retry`, M47/T47.4).
    pub(crate) present_drops: u32,
    /// The pending redraw was this window's own request (M53/T53.4,
    /// `present_needed`). **Per slot and cleared on the slot's frame**:
    /// kept anywhere else, one window's requests would decide another's
    /// presents (T89.1's injection).
    pub(crate) own_redraw: bool,
    /// The next frame presents whatever its damage says: a resize, or a
    /// dropped present's retry.
    pub(crate) must_present: bool,
    /// An agent request since this window's last frame asked for the
    /// redraw that journals it (R-g-close-57). A request that reads the
    /// journal takes that frame first ([`crate::reads_journal`]): the
    /// loop serves every queued request before any redraw, so under load
    /// `ui.lastChange` was answered from the frame before a click's.
    pub(crate) journal_owed: bool,
    /// Whether the last frame ended on M36's screen (M84/T84.6).
    pub(crate) was_failed: bool,
    /// Frames presented, redraws that presented nothing (M53/T53.4), and
    /// presents the surface dropped (M92/T92.54) — `app.presents`.
    pub(crate) presents: (u64, u64, u64),
    /// Frames an agent request presented itself (M93/T93.0,
    /// R-g-close-74) — `app.presents`' `in_requests`. An `input.*` pumps
    /// and presents inside the request (`Live::present_counted`), so the
    /// loop's redraw after it usually finds nothing left and is counted
    /// in `presents.1`; until T93.0 nothing counted the present that put
    /// the input's frame on screen, and a drive that bounded what it read
    /// by `presents.0` failed a window that had presented everything.
    #[cfg(feature = "agent")]
    pub(crate) request_presents: u64,
    /// The display interval this window last paced by — `app.presents`'
    /// `interval_ms` (M91/T91.41).
    pub(crate) interval: std::time::Duration,
    /// When the oldest input not yet on screen arrived (M60/T60.3).
    pub(crate) input_at: Option<Instant>,
    /// Whether the platform says this window can be seen (M92/T92.67):
    /// `WindowEvent::Occluded`, read by the pacing and the present.
    pub(crate) visible: bool,
    /// Times the platform said it could not — `app.presents`.
    pub(crate) occlusions: u64,
    /// Seen again since the last present: the next one records
    /// `uncover_px`.
    pub(crate) uncovered: bool,
    /// What the first present after the last uncover copied, and the
    /// window's pixels — `app.presents`.
    pub(crate) uncover_px: Option<(u64, u64)>,
    /// When this window last presented (M92/T92.67): an input that
    /// comes within an interval of it waits for the rest
    /// (`fulgurite::pacing::input_wait`).
    pub(crate) last_present: Option<Instant>,
    /// What this window last told its input method, and the caret area
    /// and focus it last placed (M80/T80.5, M91/T91.27, M92/T92.52) —
    /// `app.imeArea`, and `ime_allowed` in `app.diagnostics`.
    pub(crate) ime: crate::ime::Ime,
    /// What the platform covers at each edge, physical px, as last set on
    /// the session (M92/T92.53) — `insets` in `app.diagnostics`.
    pub(crate) insets: [u32; 4],
    /// **The surface's size, physical px, as the platform last said it**
    /// (M95/T95.24, R-i-platform-4): read from the window when it opens,
    /// and kept from each `WindowEvent::Resized` after. A frame reads this,
    /// not `Window::inner_size`, which on winit 0.30's X11 back end is a
    /// GetGeometry roundtrip to the server on every call (`just
    /// resize-cost`, `docs/results-costs-m95d.md`). `(0, 0)` before the
    /// window opens.
    pub(crate) size: (u32, u32),
    /// Whether this window's last frame drew the reload bar (M37).
    #[cfg(feature = "hot")]
    pub(crate) bar_shown: bool,
    /// This window's platform accessibility adapter (M54/T54.2).
    #[cfg(feature = "a11y")]
    pub(crate) a11y: Option<crate::a11y::Accessible>,
}

impl WindowSlot {
    /// A slot for `session`, with no window yet: `resumed` opens it.
    /// The session is lent its stack here, before any frame and before any
    /// backend exists (M81/T81.4, second review T24; M92/T92.10): the slot
    /// builds none of its own. A source with no face says so once, through
    /// `say`, the program's diagnostic hook (`FontStack::shared`), and
    /// through the agent.
    pub(crate) fn new(
        key: u32,
        mut session: Box<dyn Session>,
        images: Option<Box<dyn fulgurite::ImageSource>>,
        lender: Option<&mut fulgurite_shell::fonts::FontLender>,
        say: fn(&str),
    ) -> Self {
        // The program's lender when it names one (`Program::fonts_with`,
        // M92/T92.26), the shell's stack otherwise.
        let font = fulgurite_shell::fonts::lend_with(&mut *session, lender, say);
        WindowSlot {
            key,
            program: 0,
            opener: None,
            spec: (640, 480, fulgurite::Color(255, 255, 255, 255), crate::Prefer::Auto),
            session,
            window: None,
            backend: None,
            images,
            font,
            waker: None,
            input: translate::WindowInput::default(),
            clicks: Default::default(),
            theme_held: None,
            theme: None,
            shown: Shown::default(),
            last_frame: None,
            wait: None,
            poll_at: None,
            present_drops: 0,
            own_redraw: false,
            must_present: false,
            journal_owed: false,
            was_failed: false,
            presents: (0, 0, 0),
            #[cfg(feature = "agent")]
            request_presents: 0,
            interval: std::time::Duration::from_micros(16_667),
            visible: true,
            occlusions: 0,
            uncovered: false,
            uncover_px: None,
            last_present: None,
            input_at: None,
            ime: Default::default(),
            insets: [0; 4],
            size: (0, 0),
            #[cfg(feature = "hot")]
            bar_shown: false,
            #[cfg(feature = "a11y")]
            a11y: None,
        }
    }

    /// This window's key.
    pub fn key(&self) -> u32 {
        self.key
    }

    /// This window's session — strategy-free: a `Local<A, P, Everything>`
    /// and a `Local<A, P>` are both a `Box<dyn Session>` here.
    pub fn session(&mut self) -> &mut dyn Session {
        &mut *self.session
    }

    /// Install this window's keyed waker on it and on its session.
    pub(crate) fn set_waker(&mut self, waker: Arc<dyn fulgurite::inbox::Waker>) {
        self.session.set_waker(waker.clone());
        self.waker = Some(waker);
    }

    /// **Ask for the frame input wants** — M92/T92.67 (R-g-desk-7): at
    /// once, unless the window presented less than an interval ago, when
    /// the frame is put on the window's wait for the rest of it
    /// (`fulgurite::pacing::input_wait`); the loop wakes then, and the
    /// wake is a frame of the window's own. The input was posted already.
    pub(crate) fn ask_input_redraw(&mut self, now: Instant) {
        let since = self.last_present.map(|t| now.saturating_duration_since(t));
        match fulgurite::pacing::input_wait(since, self.interval) {
            None => self.ask_redraw(),
            Some(d) => {
                let due = now + d;
                self.wait = Some(self.wait.map_or(due, |w| w.min(due)));
            }
        }
    }

    /// Ask for a frame of this window's own — M53/T53.4. The frame it
    /// gets presents only if it changed something (`present_needed`).
    pub(crate) fn ask_redraw(&mut self) {
        if let Some(w) = &self.window {
            self.own_redraw = true;
            w.request_redraw();
        }
    }
}

/// What [`route_requests`] decided for one drain's posts.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Routed {
    /// Each delivery: the target window's key, and the answer its session
    /// gets — `Answer::Posted` with the **sender's** key as `from`.
    pub(crate) deliver: Vec<(u32, fulgurite::request::Answer<'static>)>,
    /// The target key of each post no open window had: dropped, counted.
    pub(crate) dropped: Vec<u32>,
}

/// **Where one drain's `Request::Post`s go** — M89/T89.4
/// (`docs/plan-windows.md`, "Data between windows is `Request::Post`").
///
/// Pure, so the routing is testable without a window: `from` is the key of
/// the window whose session the requests were drained from, `open` the
/// keys of every open window. A post to an open key is delivered there as
/// `Answer::Posted { from, desc }` — `from` is the sender, never the
/// target, so the receiver can answer it with a post of its own; a post to
/// a key nothing has (closed, or never opened) is dropped and its key
/// listed. Every other request is ignored here: `Win::window_requests`
/// acts on those itself.
pub(crate) fn route_requests(from: u32, requests: &[fulgurite::request::Request], open: &[u32]) -> Routed {
    use fulgurite::request::{Answer, Request};
    let mut routed = Routed::default();
    for r in requests {
        if let Request::Post { window, desc } = *r {
            if open.contains(&window) {
                routed.deliver.push((window, Answer::Posted { from, desc }));
            } else {
                routed.dropped.push(window);
            }
        }
    }
    routed
}
