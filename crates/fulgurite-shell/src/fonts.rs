//! **Where a program's faces come from, and the stack its session is
//! lent** — M92/T92.10 (`docs/seams-decision.md` §4,
//! `docs/plan-goal-fixes-d06e7bec.md`).
//!
//! Two things live here, and neither names a font library:
//!
//! - [`FontSource`], **data a program states** (`Program::fonts`): which
//!   primary faces, which fallback faces, which shaping mode. Files by
//!   path or faces by bytes, all owned, so a hot library's source can be
//!   copied out of the library and outlive it.
//! - [`Fonts`], **the stack as a session sees it**: a trait object the
//!   side that owns the renderer lends the session
//!   ([`Session::set_fonts`](crate::session::Session::set_fonts)). The
//!   session takes its measurer from it, so what a frame measures with and
//!   what the renderer draws with are one stack.
//!
//! # One path, hot or not
//!
//! A session is built with **no** stack. Whoever drives it asks
//! [`Session::font_source`](crate::session::Session::font_source), finds
//! or builds the stack for that source
//! ([`FontStack::shared`](crate::text::FontStack::shared), one per process
//! per source), and lends it back. [`lend`] is those three steps; the
//! window slot, [`Offscreen::for_session`](crate::session::Offscreen::for_session)
//! and every headless drive call it.
//!
//! In a hot window the program lives in the library and the renderer in
//! the loader, so this is how the library's session measures with the
//! loader's stack: the source crosses out as owned data, the object
//! crosses in behind this trait, and no font type of either side's font
//! library is named by the seam.
//!
//! # The limit this records
//!
//! **A source is data, not code.** A consumer who needs custom discovery
//! (fontconfig, a platform API) runs it in boot and names the files or
//! hands over the bytes. A loader that called back into the library per
//! character would hold the library's code across a swap.

use std::sync::Arc;

use fulgurite::cx::TextMeasure;

use crate::text::Shaping;

/// One face: a file and the face's index in it, or the face's bytes.
///
/// **Owned** — a path is an `Arc<str>` and bytes an `Arc<[u8]>` — because a
/// source built in a hot library must not point into that library's image
/// (`docs/seams-decision.md` §4, "Paths and bytes are owned").
///
/// Equal when they name the same face: the same path and index, or the
/// same bytes and index. Two `Bytes` sharing one allocation are equal
/// without a compare (`Arc`'s own shortcut), which is the case a process
/// meets: a source cloned per window, or stated again over one buffer.
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum FaceRef {
    /// A face file, read when the stack is built (a primary face) or when
    /// a run first needs it (a fallback face). `index` is the face's place
    /// in a collection (`.ttc`); 0 for a single face.
    File { path: Arc<str>, index: u32 },
    /// A face's bytes: a decompressed asset, a face the application
    /// fetched, or an `include_bytes!` ([`FaceRef::from_static`]). Shared,
    /// never copied, by every clone and by the stack built from it.
    Bytes { bytes: Arc<[u8]>, index: u32 },
}

impl FaceRef {
    /// The face file at `path`, face 0.
    pub fn file(path: impl Into<Arc<str>>) -> Self {
        FaceRef::File { path: path.into(), index: 0 }
    }

    /// Face `index` of the collection at `path`.
    pub fn file_at(path: impl Into<Arc<str>>, index: u32) -> Self {
        FaceRef::File { path: path.into(), index }
    }

    /// A face in a buffer the application holds, face 0. The buffer is
    /// shared, never copied: by every clone of the source, by the stack
    /// built from it, and by whatever of that stack keeps the face's bytes.
    ///
    /// **It takes the `Arc` itself** (M92/T92.13). It took anything that
    /// converts into one, and a slice converts by copying, so
    /// `FaceRef::bytes(include_bytes!(..))` allocated a copy of the face
    /// each time a source was stated. Bytes compiled into the program go
    /// through [`FaceRef::from_static`].
    pub fn bytes(bytes: Arc<[u8]>) -> Self {
        FaceRef::Bytes { bytes, index: 0 }
    }

    /// A face compiled into the program (`include_bytes!`), face 0 —
    /// M92/T92.13, R-g-close-18.
    ///
    /// **One copy per process, however many sources name it.** A program
    /// states its source in boot, and a second session, a second window
    /// and every hot swap state it again; each used to copy the face
    /// (`docs/results-text.md`, "face bytes held once"). The copy is found
    /// again by the static's address, and held weakly: it lives as long as
    /// a source or a stack uses it, and its allocation is returned at the
    /// next call after the last one stops.
    ///
    /// Not zero, because a face reference is owned
    /// (`docs/seams-decision.md` §4): a source stated in a hot library
    /// crosses to the loader, and must not point into the library's image.
    /// A program that builds its own stack with no source in between pays
    /// none: [`FontStack::from_static`](crate::text::FontStack::from_static).
    pub fn from_static(bytes: &'static [u8]) -> Self {
        type Table = Vec<(usize, usize, std::sync::Weak<[u8]>)>;
        static TABLE: std::sync::Mutex<Table> = std::sync::Mutex::new(Vec::new());
        let key = (bytes.as_ptr() as usize, bytes.len());
        let mut t = TABLE.lock().unwrap_or_else(|e| e.into_inner());
        t.retain(|(_, _, w)| w.strong_count() > 0);
        let held = t.iter().find(|(p, l, _)| (*p, *l) == key).and_then(|(_, _, w)| w.upgrade());
        let bytes = held.unwrap_or_else(|| {
            let copy: Arc<[u8]> = Arc::from(bytes);
            t.push((key.0, key.1, Arc::downgrade(&copy)));
            copy
        });
        FaceRef::Bytes { bytes, index: 0 }
    }
}

/// A face's bytes are megabytes: `Debug` prints how many, not which.
impl core::fmt::Debug for FaceRef {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            FaceRef::File { path, index } => write!(f, "File({path:?}, {index})"),
            FaceRef::Bytes { bytes, index } => write!(f, "Bytes({} B, {index})", bytes.len()),
        }
    }
}

/// The regular and bold faces.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Primary {
    /// The platform's sans-serif face: `FULGURITE_FONT` when it is set,
    /// else the first candidate pair found
    /// ([`FontStack::system`](crate::text::FontStack::system)). What a
    /// program that says nothing gets.
    #[default]
    System,
    /// These faces and no others. Without a bold, the regular face serves
    /// both weights.
    Listed { regular: FaceRef, bold: Option<FaceRef> },
}

/// The faces tried, in order, for a character the primary faces lack.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Fallbacks {
    /// The platform's list, for a [`Primary::System`] stack; none for a
    /// [`Primary::Listed`] one, which draws exactly the faces it was
    /// given.
    #[default]
    System,
    /// These, in this order. Each is read the first time a run needs it.
    Listed(Arc<[FaceRef]>),
    /// No fallback faces: a character the primary faces lack is
    /// substituted.
    None,
}

/// **Where a program's faces come from** — data only, with no function
/// pointer and no trait object, so it can cross a hot library's boundary
/// by value. `Eq` and `Hash`, so the process finds the stack it already
/// built for an equal source
/// ([`FontStack::shared`](crate::text::FontStack::shared)).
///
/// ```
/// use fulgurite_shell::fonts::{FaceRef, FontSource};
/// // A face the application ships, and nothing from the system.
/// static FACE: &[u8] = &[];
/// let source = FontSource::listed(FaceRef::from_static(FACE), None);
/// assert_ne!(source, FontSource::default());
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontSource {
    pub primary: Primary,
    pub fallbacks: Fallbacks,
    /// How runs are laid out, in the measure and in the paint
    /// (`Program::shaping`).
    pub shaping: Shaping,
}

impl FontSource {
    /// The platform's faces — the default.
    pub fn system() -> Self {
        FontSource::default()
    }

    /// `regular` and `bold` and no others: no system face is read, and a
    /// character neither has is substituted unless
    /// [`FontSource::with_fallbacks`] names more.
    pub fn listed(regular: FaceRef, bold: Option<FaceRef>) -> Self {
        FontSource { primary: Primary::Listed { regular, bold }, fallbacks: Fallbacks::None, shaping: Shaping::Basic }
    }

    /// The same source, with these fallback faces.
    pub fn with_fallbacks(mut self, faces: impl Into<Arc<[FaceRef]>>) -> Self {
        self.fallbacks = Fallbacks::Listed(faces.into());
        self
    }

    /// The same source, laid out by `shaping`.
    pub fn with_shaping(mut self, shaping: Shaping) -> Self {
        self.shaping = shaping;
        self
    }
}

/// **The one stack, as a session sees it** — what
/// [`Session::set_fonts`](crate::session::Session::set_fonts) is lent.
///
/// `Send + Sync`: one object is shared by every session and renderer of
/// the process, and a banded rasteriser reads it from several threads.
///
/// **Every method is required.** A wrapper is the likely second
/// implementor, and one that inherited a provided body would answer for
/// itself instead of what it wraps (`AGENT.md`: a provided method is right
/// for a leaf and wrong for a wrapper).
///
/// The paint side joins this trait in M92/T92.16
/// (`docs/seams-decision.md` §5); until then a renderer is handed the
/// stack [`lend`] returns.
pub trait Fonts: Send + Sync {
    /// A measurer over this stack for a display of `scale` physical pixels
    /// per logical one. The session keeps one and owns it: it holds the
    /// layout scratch, and its [`TextMeasure::generation`] is new, so no
    /// text memo measured by another is served.
    fn measurer(&self, scale: f32) -> Box<dyn TextMeasure>;
    /// How this stack lays runs out.
    fn shaping(&self) -> Shaping;
    /// What the primary face is, for a person: the file it was read from,
    /// or that it came as bytes. Reported through the agent
    /// (`app.process`'s `fonts`), so "which face did this window find" is
    /// a question with an answer.
    fn describe(&self) -> String;
}

/// **Find or build the stack `session` asks for, and lend it** — the
/// three steps every driver of a session takes
/// (`docs/seams-decision.md` §4, "One path, hot or not"): ask
/// [`Session::font_source`](crate::session::Session::font_source), take
/// the stack for it
/// ([`FontStack::shared`](crate::text::FontStack::shared)), and hand it to
/// [`Session::set_fonts`](crate::session::Session::set_fonts).
///
/// **What it returns is the stack a renderer of this session's frames must
/// draw with**: the same one, so the box a run was measured into is the box
/// it is drawn into. `None` when the source resolves to no face — no
/// system face on this machine and no `bundled-font` — and the session
/// then measures with the block stand-in, as a canvas without a face draws
/// it; the session says so through the agent.
///
/// Call it again after a hot swap: an equal source answers the same stack,
/// with nothing parsed.
pub fn lend(session: &mut dyn crate::session::Session) -> Option<Arc<crate::text::FontStack>> {
    let stack = crate::text::FontStack::shared(&session.font_source());
    session.set_fonts(stack.clone().map(|s| s as Arc<dyn Fonts>));
    stack
}
