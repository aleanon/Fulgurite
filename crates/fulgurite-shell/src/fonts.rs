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
//! (`text::FontStack::shared`, one per process
//! per source), and lends it back. `fonts::lend` is those three steps; the
//! window slot, `Offscreen::for_session`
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


/// How a font stack lays a run out — M81/T81.3
/// (`docs/plan-shaped-paint.md`, "The shaping mode is a property of the
/// `FontStack`").
///
/// - `Basic`, the default: fontdue's own layout — cmap glyphs in logical
///   order, whole-pixel advances, its own wrap. Byte for byte what every
///   stack did before the mode existed, with the `shaping` feature
///   compiled in or not (`tests/basic_placements.rs`).
/// - `Complex`, only with the shell's `shaping` feature: the
///   `fulgurite-text` shaper — bidirectional order, joining, marks,
///   UAX #14 line breaks — for the measure, the cluster query **and the
///   paint**, since both renderers place glyphs through the stack's
///   painter ([`Fonts::painter`]).
///
/// Chosen per stack, not per run or per widget: the frame's measurer, the
/// agent's audit measurer and both renderers hold clones of one stack.
/// A program chooses it with `Program::shaping` (M81/T81.4), and the
/// window takes it from `Session::font_source`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Shaping {
    #[default]
    Basic = 0,
    #[cfg(feature = "shaping")]
    Complex = 1,
}
/// One face: a file and the face's index in it, or the face's bytes.
///
/// **Owned** — a path is an `Arc<str>` and bytes a [`FaceBuffer`] — because a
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
    Bytes { bytes: FaceBuffer, index: u32 },
}

/// **A face's bytes, shared** — M102/T102.6 (R-g-close-23). Cloning
/// shares; nothing here copies but [`FaceRef::from_static`], once per
/// process.
///
/// **Not an `Arc<[u8]>`**, which it was: an `Arc<[u8]>` keeps its bytes
/// inline, so the weak reference [`FaceRef::from_static`]'s table holds
/// kept the whole face resident until the table's next lookup, and a hot
/// library's table is never looked up in after its swap, which kept one
/// copy of each static face per swap. The bytes sit behind a box here, so
/// a weak reference keeps two words and the face goes with its last user
/// (`tests/font_heap.rs`, `a_static_face_copy_is_returned_with_its_last_user`).
///
/// Equal when it is the same buffer (no compare) or the same bytes; hashed
/// by its bytes, as `Arc<[u8]>` was.
#[derive(Clone)]
pub struct FaceBuffer(Arc<Box<[u8]>>);

impl FaceBuffer {
    /// Take `bytes` as a face's buffer. A `Vec` is not copied (it may be
    /// shrunk to its length); a slice must be made a `Vec` first, which
    /// is the copy it costs, spelled out.
    pub fn new(bytes: impl Into<Box<[u8]>>) -> Self {
        FaceBuffer(Arc::new(bytes.into()))
    }
}

impl From<Vec<u8>> for FaceBuffer {
    fn from(bytes: Vec<u8>) -> Self {
        FaceBuffer::new(bytes)
    }
}

impl core::ops::Deref for FaceBuffer {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl PartialEq for FaceBuffer {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || **self == **other
    }
}

impl Eq for FaceBuffer {}

impl core::hash::Hash for FaceBuffer {
    fn hash<H: core::hash::Hasher>(&self, h: &mut H) {
        (**self).hash(h)
    }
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
    /// **It takes the buffer itself** (M92/T92.13). It took anything that
    /// converts into one, and a slice converts by copying, so
    /// `FaceRef::bytes(include_bytes!(..))` allocated a copy of the face
    /// each time a source was stated. Bytes compiled into the program go
    /// through [`FaceRef::from_static`].
    pub fn bytes(bytes: FaceBuffer) -> Self {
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
    /// a source or a stack uses it, and is returned when the last one
    /// stops (M102/T102.6: it was kept until the table's next lookup, which
    /// a swapped-out hot image never makes). What the table keeps of a
    /// dead entry is two words, dropped at its next lookup ([`FaceBuffer`]).
    ///
    /// Not zero, because a face reference is owned
    /// (`docs/seams-decision.md` §4): a source stated in a hot library
    /// crosses to the loader, and must not point into the library's image.
    /// A program that builds its own stack with no source in between pays
    /// none: `text::FontStack::from_static`.
    pub fn from_static(bytes: &'static [u8]) -> Self {
        type Table = Vec<(usize, usize, std::sync::Weak<Box<[u8]>>)>;
        static TABLE: std::sync::Mutex<Table> = std::sync::Mutex::new(Vec::new());
        let key = (bytes.as_ptr() as usize, bytes.len());
        let mut t = TABLE.lock().unwrap_or_else(|e| e.into_inner());
        t.retain(|(_, _, w)| w.strong_count() > 0);
        let held = t.iter().find(|(p, l, _)| (*p, *l) == key).and_then(|(_, _, w)| w.upgrade());
        let bytes = FaceBuffer(held.unwrap_or_else(|| {
            let copy: Arc<Box<[u8]>> = Arc::new(Box::from(bytes));
            t.push((key.0, key.1, Arc::downgrade(&copy)));
            copy
        }));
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
    /// (`text::FontStack::system`). What a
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
/// (`text::FontStack::shared`).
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
/// **Both sides of text come from here** (M92/T92.16,
/// `docs/seams-decision.md` §5): a session takes its measurer and a
/// renderer its painter, so the box a run is measured into and the glyphs
/// drawn into it are one face's. The shell's fontdue stack
/// (`text::FontStack`, behind `fonts`) is one implementor; a consumer's
/// own — a baked face, a platform's text API — is another, and a window
/// built without `fonts` draws with it and links no fontdue.
pub trait Fonts: Send + Sync {
    /// A measurer over this stack for a display of `scale` physical pixels
    /// per logical one. The session keeps one and owns it: it holds the
    /// layout scratch, and its [`TextMeasure::generation`] is new, so no
    /// text memo measured by another is served.
    ///
    /// **An implementor's measurer must answer a generation of its own**,
    /// not the trait's default 0, which is the block stand-in's: a session
    /// that measured with the stand-in and is then lent a measurer
    /// answering 0 keeps every box the stand-in measured
    /// (`fixtures/text-paint` met it, M92/T92.16).
    fn measurer(&self, scale: f32) -> Box<dyn TextMeasure>;
    /// How this stack lays runs out.
    fn shaping(&self) -> Shaping;
    /// What the primary face is, for a person: the file it was read from,
    /// or that it came as bytes. Reported through the agent
    /// (`app.process`'s `fonts`), so "which face did this window find" is
    /// a question with an answer.
    fn describe(&self) -> String;
    /// A painter over this stack: what a renderer places runs and asks
    /// glyph coverage through (`fulgurite::text::TextPaint`). One per
    /// renderer, which owns it: it holds the scratch a placing needs.
    /// `Send + Sync`, because a banded rasteriser asks coverage from its
    /// workers.
    fn painter(&self) -> Box<dyn fulgurite::text::TextPaint + Send + Sync>;
}

/// **What builds a fonts object for a source, in place of the shell's
/// fontdue stack** — M92/T92.26 (R-g-gpu-11): `Program::fonts_with`'s,
/// asked by [`lend_with`] with the session's
/// [`Session::font_source`](crate::session::Session::font_source).
/// `None` is the block stand-in. A window built without the window
/// crate's `fonts` links no font library, and draws text only through one
/// of these.
pub type FontLender = Box<dyn FnMut(&FontSource) -> Option<Arc<dyn Fonts>>>;

/// **`lend`, with a lender** — M92/T92.26: the object `lender` builds
/// for the session's source, or with none, the shell's fontdue stack
/// under `fonts` and the block stand-in without it. Lent to the session
/// ([`Session::set_fonts`](crate::session::Session::set_fonts)) and
/// returned, for the renderer to draw with. What the window crate calls,
/// so a window without `fonts` has a path to a face at all.
/// `say` hears what the stack says while it resolves (a source with no
/// face): the program's diagnostic hook (M98/T98.34).
pub fn lend_with(
    session: &mut dyn crate::session::Session,
    lender: Option<&mut FontLender>,
    say: fn(&str),
) -> Option<Arc<dyn Fonts>> {
    let fonts = fonts_for(&session.font_source(), lender, say);
    session.set_fonts(fonts.clone());
    fonts
}

/// **The fonts object for `source`** — [`lend_with`]'s choice, without a
/// session to lend it to (M92/T92.26): what `lender` builds, or with none
/// the shell's fontdue stack under `fonts` and the block stand-in
/// (`None`) without it. A headless frame of a window's program (its shot)
/// is drawn with it. `say` as [`lend_with`]'s.
pub fn fonts_for(source: &FontSource, lender: Option<&mut FontLender>, say: fn(&str)) -> Option<Arc<dyn Fonts>> {
    #[cfg(not(feature = "fonts"))]
    let _ = say;
    match lender {
        Some(f) => f(source),
        #[cfg(feature = "fonts")]
        None => crate::text::FontStack::shared(source, say).map(|s| s as Arc<dyn Fonts>),
        #[cfg(not(feature = "fonts"))]
        None => None,
    }
}

/// **Find or build the stack `session` asks for, and lend it** — the
/// three steps every driver of a session takes
/// (`docs/seams-decision.md` §4, "One path, hot or not"): ask
/// [`Session::font_source`](crate::session::Session::font_source), take
/// the stack for it (`text::FontStack::shared`), and hand it to
/// [`Session::set_fonts`](crate::session::Session::set_fonts).
///
/// **What it returns is the object a renderer of this session's frames
/// must draw with**: the same one, so the box a run was measured into is
/// the box it is drawn into. The fonts object and not the stack since
/// M92/T92.16: a renderer takes its painter from it ([`Fonts::painter`])
/// and names no font library. `None` when the source resolves to no face
/// — no system face on this machine and no `bundled-font` — and the
/// session then measures with the block stand-in, as a canvas without a
/// face draws it; the session says so through the agent.
///
/// Call it again after a hot swap: an equal source answers the same
/// object ([`same`]), with nothing parsed.
///
/// Behind `fonts`: it builds the shell's fontdue stack. A driver with
/// its own implementor of [`Fonts`] hands it to
/// [`Session::set_fonts`](crate::session::Session::set_fonts) itself.
#[cfg(feature = "fonts")]
pub fn lend(session: &mut dyn crate::session::Session) -> Option<Arc<dyn Fonts>> {
    lend_with(session, None, crate::program::stderr_diagnostic)
}

/// Whether two lent objects are one: the same allocation, not merely
/// equal stacks. What a window compares after a hot swap to decide
/// whether its backend needs the new build's fonts
/// (`backend::Backend::set_font`); two absent ones are the same.
pub fn same(a: Option<&Arc<dyn Fonts>>, b: Option<&Arc<dyn Fonts>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => core::ptr::addr_eq(Arc::as_ptr(a), Arc::as_ptr(b)),
        (None, None) => true,
        _ => false,
    }
}
