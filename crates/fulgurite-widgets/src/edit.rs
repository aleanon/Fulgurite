//! Where an editing step lands — M45/T45.5, R10-F7.
//!
//! Both editors, `TextInput` and `TextArea`, step their caret and delete
//! through these two functions, and the three composites edit through
//! them. They used to step by `char`, so Backspace after a combining
//! accent, a ZWJ family, a flag or a skin-tone emoji left half of it:
//! 0 of 40 cases whole in `fulgurite-shell/tests/graphemes.rs`
//! (`docs/results-text.md` T45.0).
//!
//! **By extended grapheme cluster where there is an allocator**, from
//! `unicode-segmentation`: the unit a reader sees as one character. It is
//! `no_std` and allocation-free, and it is behind this crate's `alloc`
//! feature all the same, so the leaf profile — no `std`, no allocator,
//! `fixtures/embedded` — links none of its tables and keeps stepping by
//! `char` (`docs/results-embedded.md`). A `char` step still never splits
//! a character's bytes, which is what keeps a slice from panicking.
//!
//! Where a shaper's clusters exist they still *place* the caret; these
//! decide where editing stops.

/// The boundary before `at` in `s`, if any. An `at` inside a character
/// answers where that character's cluster starts (M92/T92.96,
/// R-g-close-41): the grapheme cursor slices at the offset it is given,
/// so an unsnapped one panicked inside `unicode-segmentation`.
pub(crate) fn prev_boundary(s: &str, at: usize) -> Option<usize> {
    let at = at.min(s.len());
    if at == 0 {
        return None;
    }
    if !s.is_char_boundary(at) {
        return Some(floor_boundary(s, at));
    }
    #[cfg(feature = "alloc")]
    {
        let mut c = unicode_segmentation::GraphemeCursor::new(at, s.len(), true);
        if let Ok(Some(b)) = c.prev_boundary(s, 0) {
            return Some(b);
        }
    }
    // `get`, never `s[..at]`: a range slice of a `str` can panic, and its
    // message links 2.3 KB of formatting into a firmware whose handler
    // shows none of it (M92/T92.40; `scripts/check_text.sh` forbids the
    // symbols). `at` is a character boundary here, so `get` answers.
    s.get(..at)?.char_indices().next_back().map(|(i, _)| i)
}

/// The last boundary at or before `at` in `s` — M80/T80.3, for
/// [`crate::fit::cut`]: a byte offset snapped **down** to where a reader's
/// character starts, so a cut there never keeps half a ZWJ family, a flag
/// or a skin tone. `at` past the end is the end; 0 is always a boundary.
///
/// By grapheme where there is an allocator and by `char` in the leaf
/// tier, the module's rule: a `char` snap still never splits a
/// character's bytes, so the slice it bounds cannot panic.
pub(crate) fn floor_boundary(s: &str, at: usize) -> usize {
    let mut at = at.min(s.len());
    while !s.is_char_boundary(at) {
        at -= 1;
    }
    #[cfg(feature = "alloc")]
    {
        let mut c = unicode_segmentation::GraphemeCursor::new(at, s.len(), true);
        if let Ok(false) = c.is_boundary(s, 0) {
            if let Ok(Some(b)) = c.prev_boundary(s, 0) {
                return b;
            }
        }
    }
    at
}

/// Whether `at` is a grapheme boundary in `s` — M91/T91.25,
/// R-widgets-text-4: where a press may put the caret. A shaper reports a
/// cluster per character, so the nearest cluster to a click can sit
/// inside a flag, between a letter and its accent, or inside a ZWJ
/// family, and the next keystroke split it. The text's two ends are
/// boundaries; by `char` in the leaf tier, the module's rule.
pub(crate) fn is_boundary(s: &str, at: usize) -> bool {
    if at > s.len() || !s.is_char_boundary(at) {
        return false;
    }
    #[cfg(feature = "alloc")]
    {
        let mut c = unicode_segmentation::GraphemeCursor::new(at, s.len(), true);
        if let Ok(b) = c.is_boundary(s, 0) {
            return b;
        }
    }
    true
}

/// The first boundary at or after `at` in `s` — M100/T100.6
/// (R-o-widgets-text-4): where an insert leaves the caret. Text inserted
/// before a combining mark, the second half of a flag or another extender
/// joins the cluster that follows it, so the inserted text's end is inside
/// a grapheme; the caret steps past that cluster, as every other move
/// steps by whole clusters. `at` past the end is the end.
pub(crate) fn ceil_boundary(s: &str, at: usize) -> usize {
    if at >= s.len() {
        return s.len();
    }
    if is_boundary(s, at) {
        return at;
    }
    next_boundary(s, at).unwrap_or(s.len())
}

/// The boundary after `at` in `s`, if any; an `at` inside a character
/// steps from where its cluster starts, as [`prev_boundary`] snaps.
pub(crate) fn next_boundary(s: &str, at: usize) -> Option<usize> {
    if at >= s.len() {
        return None;
    }
    let at = if s.is_char_boundary(at) { at } else { floor_boundary(s, at) };
    #[cfg(feature = "alloc")]
    {
        let mut c = unicode_segmentation::GraphemeCursor::new(at, s.len(), true);
        if let Ok(Some(b)) = c.next_boundary(s, 0) {
            return Some(b);
        }
    }
    s.get(at..)?.chars().next().map(|c| at + c.len_utf8())
}

/// What a paste keeps of `text` — M45/T45.7: every non-control
/// character, and, when `lines` is set, each line ending as one `'\n'`
/// (`\r\n` and a lone `\r` normalised). A single-line field passes
/// `false` and keeps no line break at all.
///
/// **A line ending is every character [`fulgurite::text::ends_line`]
/// names** (M98/T98.6, R-m-widgets-text-1), the set every measurer
/// breaks at: until then the filter asked `is_control`, and the line and
/// paragraph separators U+2028 and U+2029 are not control characters, so
/// a single-line field kept them and laid its value out on three lines.
/// A multi-line field keeps each as `'\n'`, the one break its line
/// helpers read.
///
/// Borrowed when nothing is dropped, which is the common paste; an owned
/// copy otherwise. The leaf profile has no allocator to copy into, so
/// there it keeps the text up to the first character it would drop.
pub(crate) fn printable(text: &str, lines: bool) -> Str<'_> {
    // line-break: this is the filter that makes `'\n'` the one break a
    // multi-line field keeps; it asks `ends_line` for the rest
    let ends = fulgurite::text::ends_line;
    let clean = |c: char| !(c.is_control() || ends(c)) || (lines && c == '\n');
    if !text.contains('\r') && text.chars().all(clean) {
        return Str::Borrowed(text);
    }
    #[cfg(feature = "alloc")]
    {
        let mut out = alloc::string::String::with_capacity(text.len());
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\r' if lines => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    out.push('\n');
                }
                c if lines && ends(c) => out.push('\n'),
                c if clean(c) => out.push(c),
                _ => {}
            }
        }
        Str::Owned(out)
    }
    #[cfg(not(feature = "alloc"))]
    {
        let end = text.char_indices().find(|&(_, c)| c == '\r' || !clean(c)).map_or(text.len(), |(i, _)| i);
        // `end` is a `char_indices` offset, so `get` always answers; see
        // `prev_boundary` for why this is not a range slice.
        Str::Borrowed(text.get(..end).unwrap_or(text))
    }
}

/// **`text` with only the line breaks a field keeps** — M98/R-m-close-4:
/// a multi-line field (`lines`) keeps each [`fulgurite::text::ends_line`]
/// character as `'\n'` (`\r\n` as one), and a single-line field keeps
/// none. Every other character is kept, so an application's tab or
/// control character is still its own business; the line breaks are the
/// field's, since its line helpers and every measurer must agree on them.
/// The path an application's `set_str`, `new` and `insert` take, where
/// [`printable`] is typing's and paste's.
///
/// Borrowed when nothing changes; with no allocator, the text up to the
/// first character it would change.
pub(crate) fn line_breaks(text: &str, lines: bool) -> Str<'_> {
    // line-break: this is the filter that makes `'\n'` the one break a
    // multi-line field keeps; it asks `ends_line` for the rest
    let ends = fulgurite::text::ends_line;
    let kept = |c: char| !ends(c) || (lines && c == '\n');
    if text.chars().all(kept) {
        return Str::Borrowed(text);
    }
    #[cfg(feature = "alloc")]
    {
        let mut out = alloc::string::String::with_capacity(text.len());
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\r' if lines => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    out.push('\n');
                }
                c if ends(c) => {
                    if lines {
                        out.push('\n');
                    }
                }
                c => out.push(c),
            }
        }
        Str::Owned(out)
    }
    #[cfg(not(feature = "alloc"))]
    {
        let end = text.char_indices().find(|&(_, c)| !kept(c)).map_or(text.len(), |(i, _)| i);
        Str::Borrowed(text.get(..end).unwrap_or(text))
    }
}

/// A borrowed or, with an allocator, owned string — `Cow` without
/// requiring `alloc`.
pub(crate) enum Str<'a> {
    Borrowed(&'a str),
    #[cfg(feature = "alloc")]
    Owned(alloc::string::String),
}

impl core::ops::Deref for Str<'_> {
    type Target = str;
    fn deref(&self) -> &str {
        match self {
            Str::Borrowed(s) => s,
            #[cfg(feature = "alloc")]
            Str::Owned(s) => s,
        }
    }
}

// --- Words, clicks and line ends — M45/T45.6, R10-F14 -----------------

// The four below are the `editing` feature's (M92/T92.44 for
// `TextInput`, M92/T92.45 for `TextArea`, R-g-close-50): only the event
// arms that feature compiles ask them, so the leaf tier has none of them.
// `next_word` and `prev_word` stay, for the widgets' public word moves,
// which a firmware that never calls them does not link.

/// The modifier that makes Left and Right move by word: Alt on macOS,
/// Ctrl elsewhere, which is each platform's own convention.
#[cfg(feature = "editing")]
pub(crate) const WORD: fulgurite::event::Mods =
    if cfg!(target_os = "macos") { fulgurite::event::Mods::ALT } else { fulgurite::event::Mods::CTRL };

/// The modifier that makes Home and End go to the buffer's ends rather
/// than the line's: Cmd on macOS, Ctrl elsewhere.
#[cfg(feature = "editing")]
pub(crate) const JUMP: fulgurite::event::Mods =
    if cfg!(target_os = "macos") { fulgurite::event::Mods::META } else { fulgurite::event::Mods::CTRL };

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Walk `s`'s word segments in order as `(start, end, is_word)`, until
/// `f` answers `true`.
///
/// **By Unicode word boundary where there is an allocator** (UAX #29,
/// `unicode-segmentation`'s `split_word_bound_indices`), so `don't` and
/// `3.14` are one word each; a segment is a word when it holds a letter,
/// a digit or `_`. The leaf profile has no tables linked, as for
/// graphemes above, and groups runs of word characters instead.
fn segments(s: &str, mut f: impl FnMut(usize, usize, bool) -> bool) {
    #[cfg(feature = "alloc")]
    {
        use unicode_segmentation::UnicodeSegmentation;
        for (i, w) in s.split_word_bound_indices() {
            if f(i, i + w.len(), w.chars().any(is_word_char)) {
                return;
            }
        }
    }
    #[cfg(not(feature = "alloc"))]
    {
        let mut chars = s.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            let word = is_word_char(c);
            let mut end = i + c.len_utf8();
            while let Some(&(j, d)) = chars.peek() {
                if !word || !is_word_char(d) {
                    break;
                }
                end = j + d.len_utf8();
                chars.next();
            }
            if f(i, end, word) {
                return;
            }
        }
    }
}

/// Word-Right from `at`: the end of the next word, skipping whatever
/// separates it — or the buffer's end. `None` at the end already.
pub(crate) fn next_word(s: &str, at: usize) -> Option<usize> {
    if at >= s.len() {
        return None;
    }
    let mut to = s.len();
    segments(s, |_, b, word| {
        let hit = word && b > at;
        if hit {
            to = b;
        }
        hit
    });
    Some(to)
}

/// Word-Left from `at`: the start of the word the caret is in or the one
/// before it — or 0. `None` at the start already.
pub(crate) fn prev_word(s: &str, at: usize) -> Option<usize> {
    let at = at.min(s.len());
    if at == 0 {
        return None;
    }
    let mut to = 0;
    segments(s, |a, _, word| {
        if a >= at {
            return true;
        }
        if word {
            to = a;
        }
        false
    });
    Some(to)
}

/// The segment a double click at `at` selects: the word under it. A
/// click just past a word's last character lands on the boundary after
/// it, and selects that word rather than the space beside it.
#[cfg(feature = "editing")]
pub(crate) fn word_at(s: &str, at: usize) -> core::ops::Range<usize> {
    let mut prev: Option<(usize, usize, bool)> = None;
    let mut got = None;
    segments(s, |a, b, word| {
        if a <= at && at < b {
            got = Some(match prev {
                Some((pa, pb, true)) if !word && a == at && pb == at => pa..pb,
                _ => a..b,
            });
            return true;
        }
        prev = Some((a, b, word));
        false
    });
    got.or_else(|| prev.map(|(a, b, _)| a..b)).unwrap_or(0..0)
}

/// The `\n`-delimited line holding `at`, without its line break.
#[cfg(feature = "editing")]
pub(crate) fn line_at(s: &str, at: usize) -> core::ops::Range<usize> {
    // line-break: its callers are `TextArea`'s, whose value holds only `'\n'`
    // as a break (`printable`, `line_breaks`); a `TextInput`'s holds none
    let at = at.min(s.len());
    // `get`, not a range slice (see `prev_boundary`). An `at` inside a
    // character, which was a panic, answers the string's last line.
    let lo = s.get(..at).unwrap_or(s).rfind('\n').map_or(0, |i| i + 1);
    let hi = s.get(at..).map_or(s.len(), |t| t.find('\n').map_or(s.len(), |i| at + i));
    lo..hi
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M92/T92.40: `line_at` reads with `str::get`, so an offset inside a
    /// character is answered and not a panic. With the range slices back
    /// the second assertion panics ("byte index 1 is not a char
    /// boundary"). `prev_boundary` and `next_boundary` are asked the same
    /// since M92/T92.96 (R-g-close-41): with grapheme data their cursor
    /// sliced at the offset and panicked inside `unicode-segmentation`
    /// ("byte index 1 is not a char boundary"); they snap down first now,
    /// so the step lands where the character starts or after it ends.
    #[test]
    fn an_offset_inside_a_character_is_answered_not_a_panic() {
        let s = "é\nb";
        assert!(!s.is_char_boundary(1), "the setup: offset 1 is inside 'é'");
        // `line_at` is the `editing` feature's (M92/T92.45).
        #[cfg(feature = "editing")]
        {
            assert_eq!(line_at(s, 1), 3..4, "the last line");
            assert_eq!(line_at(s, 3), 3..4);
            assert_eq!(line_at(s, 0), 0..2);
        }
        assert_eq!(prev_boundary(s, 3), Some(2));
        assert_eq!(prev_boundary(s, 1), Some(0), "before an offset inside 'é' is where 'é' starts");
        assert_eq!(next_boundary(s, 1), Some(2), "after an offset inside 'é' is where 'é' ends");
        let flag = "a\u{1F1F3}\u{1F1F4}b";
        assert_eq!(prev_boundary(flag, 3), Some(1), "inside a flag's first regional indicator");
        // By grapheme the step clears the whole flag; the leaf tier steps
        // by `char`, the module's rule, and clears one indicator.
        let whole = if cfg!(feature = "alloc") { 9 } else { 5 };
        assert_eq!(next_boundary(flag, 3), Some(whole), "inside a flag's first regional indicator");
    }
}
