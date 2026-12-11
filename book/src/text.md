# Text

Text is where GUI projects spend their years — [What it
costs](./costs.md) quotes the spec on that — so this chapter is mostly
about which layer owns what, and why the seams are where they are.

## Storage: a widget field, generic over the profile

Text lives in a *widget field*, not in a sibling with a getter. The
reason is the one that keeps coming up: **only owned storage can know
when to invalidate.** Mutation goes through the widget, so the widget can
mark its measurement stale. A getter cannot observe that application
state changed, and would have to re-measure every frame.

Storage is generic — anything that is `AsRef<str> + Default` — so each
profile can choose:

* `&'static str` — no allocator at all. It is what a `Label` holds when
  you write no parameter.
* `InlineText<N>` — an inline buffer: `no_std`, with a bounded maximum.
* `String` — owned and growable, where there is an allocator.
* `Cow<'static, str>` — a literal costs nothing and an owned string is
  there when a value is computed. Nothing defaults to it; you write
  `Label<Cow<'static, str>>`.

A widget that is *edited* cannot hold a `&'static str`, so `TextInput`
and `TextArea` default to `DefaultTextStorage` instead: `String` where
there is an allocator, `InlineText<64>` where there is not.

```rust
# extern crate fulgurite;
# extern crate fulgurite_widgets;
use std::any::TypeId;
use std::borrow::Cow;
use fulgurite::text::DefaultTextStorage;
use fulgurite_widgets::prelude::*;

fn same<A: 'static, B: 'static>() -> bool {
    TypeId::of::<A>() == TypeId::of::<B>()
}

fn main() {
    // This book builds with an allocator, so the editable default is `String`.
    assert!(same::<DefaultTextStorage, String>());
    assert!(same::<TextInput, TextInput<String>>());
    assert!(same::<TextArea, TextArea<String>>());
    // A bare `Label` borrows a literal.
    assert!(same::<Label, Label<&'static str>>());
    // `Cow` is yours to ask for.
    let mut title: Label<Cow<'static, str>> = Label::default();
    title.text.set(Cow::Borrowed("a literal"));
    assert!(matches!(*title.text, Cow::Borrowed(_)));
}
```

## Measurement: a trait, so the stack is swappable

`TextMeasure` is the seam. Everything that lays out text takes one, and
three implementations exist at different points on the cost curve:

| implementation | needs | gives |
|---|---|---|
| `BakedFace` | nothing — a `&'static` table in flash | measures and places without an allocator; `fulgurite-device`'s `Band::baked` draws it |
| `FontMetrics` (`fontdue`) | `alloc`, `std` | real outlines, real metrics |
| `fulgurite-text` | its own crate, reached by the shell's `shaping` feature | cluster-correct segmentation, Arabic joining, Indic reordering, bidi runs — **measured and painted** by a `FontStack` in `Shaping::Complex`, which a program chooses with `Program::shaping` |

`BakedFace` exists because of a gap worth remembering: `FontMetrics` is a
`std` crate living in the shell, so until the baked face was written the
embedded device had **no measurer at all** — and a fixture was laying out
a `Label` whose glyphs nothing could draw.

A baked face is the application's: `cargo run -p bake-font -- <font.ttf>
<px> <out.rs>` writes one, with `--chars` for the characters (hex code
points and ranges; printable ASCII if you say nothing), `--bpp` for the
depth (8, 4, 2 or 1 bits a pixel) and `--name` for a second face in the
same crate. It holds one size. A run at another size is advanced by a
linear scale and drawn from the baked bitmap scaled to the nearest source
pixel, so it is the right size and looks like a scaled bitmap; a second
size that should look right is a second face.
`docs/results-embedded.md` ("The baked face draws") has what the record
and each depth cost in flash.

## Line height: a style field, CSS's rule

`line_height` is a `Style` field, so a stylesheet sets it — `.line_height(1.5)`
on a `Patch`, `line-height: 1.5` in a `.lss`. It is a **ratio** of the font
size, kept as sixteenths in one byte, and `0` (the default) is the face's own
spacing, which is what every tree had before the field existed. The rule is
CSS's and iced's: *n* lines are `n × pitch` tall, a single line included, and
each line's glyphs sit at half-leading inside its pitch. Below the face's own
spacing the box grows by the difference rather than let ascenders leave it,
because nothing clips a run. A widget reads it when its seed says so
(`Seed::reads`, the mask the sheet lint compares a rule against), and the lint
reports a rule that sets it on a kind whose seed does not: `Label`,
`Selectable`, `TextArea` and `RichText` declare it today, and a `Fixed` does
not.

```rust
# extern crate fulgurite;
# extern crate fulgurite_widgets;
use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite::style::{lint_sheet_deep, Fields, Patch, Rule, Selector, SheetIssue};
use fulgurite::Widget;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    note: Selectable,
    bar: Fixed,
}

fn main() {
    let sheet = [
        Rule::new(Selector::Kind("selectable"), Patch::new().line_height(1.5)),
        Rule::new(Selector::Kind("fixed"), Patch::new().line_height(1.5)),
    ];
    let mut found = Vec::new();
    lint_sheet_deep(&mut Ui::default(), Stylesheet::new(&sheet), &mut |f| found.push((f.rule, f.issue)));
    // Rule 1 changes nothing and is named; rule 0 is a rule that works.
    assert_eq!(found, [(1, SheetIssue::Unread(Fields::LINE_HEIGHT))]);

    // The widgets this chapter names, asked of their own seeds.
    let reads = |seeds: &[fulgurite::style::Seed], f: Fields| seeds[0].reads.contains(f);
    assert!(reads(<Label as Widget>::SEEDS, Fields::LINE_HEIGHT));
    assert!(reads(<Selectable as Widget>::SEEDS, Fields::LINE_HEIGHT));
    assert!(reads(<TextArea as Widget>::SEEDS, Fields::LINE_HEIGHT));
    assert!(reads(<RichText as Widget>::SEEDS, Fields::LINE_HEIGHT));
    // And the next section's field.
    assert!(reads(<Label as Widget>::SEEDS, Fields::OVERFLOW));
    assert!(reads(<Selectable as Widget>::SEEDS, Fields::OVERFLOW));
    assert!(reads(<AppBar as Widget>::SEEDS, Fields::OVERFLOW));
    assert!(!reads(<TextArea as Widget>::SEEDS, Fields::OVERFLOW));
}
```

The showcase's `Label` demo restyles its paragraph from a switch, by making
the program's sheet a function of the switch:

```text
{{#include ../../examples/showcase/src/main.rs:line_height}}
```

What it measures and costs is in `docs/results-text.md` (M80/T80.2).

## Overflow: one line, cut where a reader's character ends

`overflow` is the other text-flow field: `TextOverflow::Wrap` (the default),
`Clip` or `Ellipsis` — `text-overflow: ellipsis` in a `.lss`. `Clip` and
`Ellipsis` make the text **one line, cut in layout**: the widget keeps the
longest prefix whose width, with the `…`'s, fits the width it occupies, and
paints only that. The prefix ends on a grapheme boundary, so a ZWJ family, a
flag or a skin tone is kept whole or dropped whole, and a hard line break ends
the visible line. `Clip` is the same cut with no mark, not a run clipped
mid-glyph: a run that reached past its node would also be damaged past it.
`Label`, `Selectable` and `AppBar` declare it in their seeds (a bar is one
line, so it reads `Wrap` as `Ellipsis`), which the snippet above asserts; the
screen reader still gets the whole text. Without an
allocator a `Label` reads every mode as `Wrap`, because the cut did not fit the
firmware's budget. The same demo's second switch:

```text
{{#include ../../examples/showcase/src/main.rs:text_overflow}}
```

What the cut costs, in shaping and in flash, is in `docs/results-text.md`
and `docs/results-embedded.md` (M80/T80.3).

## Selecting text you cannot edit

A `Label` paints text; a `Selectable` is a label a reader can select and
copy. It takes focus, a press puts the caret, a drag extends the
selection, a double press takes a word and a triple press (or Ctrl+A)
the whole text, and losing focus clears it. From the keyboard, Shift
with the arrows, Home or End extends the selection from the caret, and a
plain arrow still moves focus on. The copy is the window's
ordinary Ctrl+C, because the widget answers the same question a text
field does — "what is selected?" — at the one node it shares with its
label. Ctrl+X copies too, and deletes nothing: the text is not the
widget's to change. The showcase's demo opens with its paragraph
selected, and its readout counts what is:

```text
{{#include ../../examples/showcase/src/catalog.rs:selectable}}
```

It selects a `Label`'s one run, so it does not select `RichText` or
`Markdown`, which paint word by word. It needs an allocator (its
cluster list is a `Vec`), so the leaf firmware does not link it; what it
costs, and why its highlight is lighter than a field's, is in
`docs/results-text.md` (M80/T80.4).

## Text at an angle

A glyph bitmap sits on the pixel grid, so a `Label` cannot turn. A
`VectorText` asks the measurer for its run's **outlines** instead
(`TextMeasure::outline`) and paints them as one path whose transform is
its rotation — on the software canvas and the GPU alike. Its box is the
turned run, so its ink stays inside it at every angle, and hit testing
stays on that box. The showcase turns one run three ways:

```text
{{#include ../../examples/showcase/src/catalog.rs:vectortext}}
```

The outlines come from the measurer, so any measurer can supply them.
This stand-in draws each character as a 10 × 20 px box, and the run
turned on its side is laid out in the turned box:

```rust
# extern crate fulgurite;
# extern crate fulgurite_widgets;
use fulgurite::cx::{PathSink, TextMeasure};
use fulgurite::display::PathEl;
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, LayoutCx, NodeState, Point, Size};
use fulgurite_widgets::VectorText;

/// A measurer whose glyphs are boxes, 10 px a character and 20 px tall.
struct Boxes;

impl TextMeasure for Boxes {
    fn measure(&mut self, text: &str, _size: f32, _max_w: f32) -> Size {
        Size { w: 10.0 * text.chars().count() as f32, h: 20.0 }
    }
    // The run's frame: its top-left at the origin, y down.
    fn outline(&mut self, text: &str, _size: f32, _weight: f32, sink: &mut dyn PathSink) -> bool {
        for k in 0..text.chars().count() {
            let x = 10.0 * k as f32;
            sink.el(PathEl::Move(Point { x: x + 1.0, y: 2.0 }));
            sink.el(PathEl::Line(Point { x: x + 9.0, y: 2.0 }));
            sink.el(PathEl::Line(Point { x: x + 9.0, y: 18.0 }));
            sink.el(PathEl::Close);
        }
        true
    }
}

fn main() {
    let mut run = VectorText::new("Vertical", 90.0);
    let style = [<VectorText as Widget>::type_defaults()];
    let mut st = [NodeState::default()];
    let limits = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 400.0 };
    let mut boxes = Boxes;
    let size = Node::layout(&mut run, &mut LayoutCx::new(&mut boxes), limits, &style, &mut st, 0);
    // Eight characters, 80 x 20, on their side.
    assert_eq!((size.w, size.h), (20.0, 80.0));
    assert!(run.is_vector());
}
```

A measurer with no outlines — the block stand-in, a baked face — answers
`false`, and the widget paints its string level in a box its own size:
visible beats faithful. The window's `FontMetrics` answers from the
font's own outlines only with the window crate's `vector-text` feature,
off by default because the font stack then keeps its faces' bytes; what
that costs, and what an uncached frame of turned text costs on the
software canvas, is in `docs/results-paint-vocabulary.md` (M82/T82.7,
M82/T82.8).

## A program names its faces

A window needs a face before it can measure a label, and by default it
takes the system's: a short list of places a sans-serif face lives on
each platform, tried in order, with a longer list of fallback faces
behind it for the scripts the first one lacks. That is the right default
and the wrong only answer. An application with a brand face, one that
wants the same layout on every machine, or one running where the list
does not look, says which faces it means:

```rust
# extern crate fulgurite_shell;
use fulgurite_shell::fonts::{FaceRef, Fallbacks, FontSource, Primary};

// What a program that says nothing gets.
assert_eq!(FontSource::system().primary, Primary::System);

// Two files the application ships, and nothing from the system.
let brand = FontSource::listed(
    FaceRef::file("assets/Brand-Regular.ttf"),
    Some(FaceRef::file("assets/Brand-Bold.ttf")),
);
assert_eq!(brand.fallbacks, Fallbacks::None);

// A source is data, so two that name the same faces compare equal.
assert_eq!(brand, brand.clone());
assert_ne!(brand, FontSource::system());
```

`application(boot).fonts(brand)` hands it over, and from there one stack
serves everything that touches text: the session's measurer, the agent's
audit, the window's renderer and every headless frame. A face can also be
bytes: `FaceRef::from_static(include_bytes!(..))` is how a face is shipped
inside the binary, and `FaceRef::bytes` takes a buffer the application
already shares. Either way the stack holds the buffer it was given and
makes no copy of its own; `docs/results-text.md` ("face bytes held once")
has the count.

**The source is data, never code.** A file by path or a face by bytes,
and nothing that calls back. That is what lets it cross a hot-reload
boundary: the program lives in the library, the renderer in the window,
and the window asks the library's session *which* faces and lends it
the stack built from the answer. A source that was a closure would leave
the window holding the old build's code after a swap. An application that
needs discovery of its own, such as fontconfig, runs it in boot and names
what it found (`docs/seams-decision.md` §4).

Three smaller doors. `FULGURITE_FONT` names a regular face file the
system list tries first, for a machine whose fonts are somewhere unusual,
with no rebuild. The shell's `bundled-font` feature, off by default,
compiles one face into the binary and uses it when the system has none,
so text is never drawn as blocks. And when a session does end up with no
face, it says so: `app.diagnostics` reports `fonts.face` as `block`.

**Painting is a trait too.** Measuring was always one (`TextMeasure`);
since M92 a renderer asks its font two things through the core's
`TextPaint`: place this run, and give this glyph's coverage. The software
canvas and the GPU renderer draw through it and name no font library, so
a face of your own (a baked bitmap face, a platform's text API) is one
object that hands out both sides: the shell's `Fonts`, whose `measurer`
a session takes and whose `painter` a renderer takes. One object, so a
run is drawn by the face that measured its box. `fixtures/text-paint`
does it for a baked face with the shell's `session` feature alone, and
its graph holds no fontdue; the stack described above is the same trait,
behind `fonts` (`docs/seams-decision.md` §5).

## Complex scripts are a crate, not a feature

`fulgurite-text` is separate on purpose. That is the M15 gating
policy's *strongest* mechanism: nothing enters the dependency graph
unless it is named in a manifest. Cargo features are additive and unified
across a build, so a feature would let one dependent's choice become
everyone's — including the embedded targets that cannot afford a shaper.

`docs/text-render-adoption-decision.md` records a different stack being
measured against this one and declined, with reasons.

Since M81 the shell, which paints, reaches the shaper through its own
`shaping` feature, off by default: a build that does not name it compiles
no shaper, and a window turns it on by forwarding
`fulgurite-winit/shaping` (`docs/plan-shaped-paint.md`).

**It measures and paints, when a program asks.** Until M81 the shaper
decided only the box and the carets, and the canvas drew the original
string with its own glyph lookup — Arabic measured joined and painted
unjoined. Since M81 a `FontStack` in `Shaping::Complex` shapes in the
one function both renderers place glyphs through, and
`Program::shaping(Shaping::Complex)` chooses it for the whole program:
its window, its measurer, the agent's audit and every headless shot take
the one mode, so a box and its glyphs cannot disagree
(`docs/plan-shaped-paint.md`; `docs/text-render-adoption-decision.md`
says why it is not a glyph command). `Basic`, the default, is what every
program had before.

**Carets and selections follow the shaped run** (M81/T81.5). In
right-to-left text a letter's caret is at its left, and where a line changes
direction one offset has two places on screen — the end of the run that
stops there and the start of what follows — so the shaper reports both,
and a field puts its caret at the second. A press lands on the nearest
leading edge, so a press at the left end of a right-to-left line puts
the caret at the line's logical end. The highlight is the part a
reader would expect, never the letters between two selected parts:

```text
{{#include ../../crates/fulgurite-widgets/src/caret.rs:tint_rule}}
```

A `TextArea` paints each wrapped line as its own run, so it tells the
renderer which way the line's **paragraph** runs (M100/T100.1): a line of
an English paragraph that starts with a Hebrew word is laid out left to
right, as its carets are. A neutral at a line's edge, or an isolate left
open across a break, is still resolved against the line alone, which is a
recorded limit (`docs/results-text.md`, M100/T100.1).

Left and Right still step through the text in reading order, not across
the screen (`docs/plan-shaped-paint.md`, "Not in M81"); the gates and
their numbers are in `docs/results-text.md` (M81/T81.5).

**A shaped glyph lands on a third of a pixel** (M81/T81.8). A shaper's
advances are fractional, and rounding each glyph to a whole pixel makes
the gaps in a word uneven, so a `Complex` run's glyphs are drawn at the
nearest third: three bitmaps per glyph at most, derived from the
rasteriser's own 3× horizontal raster, keyed apart in the glyph cache.
Both renderers choose the column and the third in one function:

```text
{{#include ../../crates/fulgurite/src/text.rs:pen_rule}}
```

A `Basic` glyph has no phase, so nothing a program drew before M81 moves.
What the thirds cost a real screen, and how close each is to the glyph
really moved a third, are in `docs/results-text.md` (M81/T81.7, M81/T81.8).

## Localisation: parts, not a feature

The framework does not localise an application. The core has two parts
an application can use by hand, and no host, session or `Program` calls
either of them.

- A `Catalogue` is a sorted `&'static [(&str, &str)]` — the same shape a
  baked font uses, and for the same reason: on an embedded target it
  lives in flash and costs no RAM. An application looks its own strings
  up in it and writes them into its labels. There is no locale a program
  can switch at run time, and no catalogue loaded from a file.
- `mirror_styles` swaps start and end alignment and left and right
  padding in a resolved style array. It does not reverse a row, and the
  next stylesheet or palette change undoes it.

So **right-to-left layout is not available from a window**: an Arabic or
Hebrew application gets its text shaped right to left inside each run,
and a left-to-right arrangement of everything around it. Holding a
direction in the host and reversing rows is a milestone of its own,
queued and not started; `docs/plan-goal-fixes-d06e7bec.md` §5 records
it.

**"Each run" includes one word of a `RichText` or a `Markdown`**
(M100/T100.29). Those two place a paragraph word by word, and each word
is a run: it is shaped right to left inside itself, and the words are
placed left to right in source order. A Hebrew sentence in either widget
puts its first word leftmost, where its reader looks for the last; a
`Label` or a `TextArea`, which shape a line whole, do not. The word order
belongs to the same direction milestone, and
`crates/fulgurite-shell/tests/rich_word_order.rs` holds today's order so
that building it changes this paragraph in the same commit.

A word there ends at a break opportunity, not at every space: a no-break
space (U+00A0, the narrow U+202F, the figure U+2007) joins the words beside
it, so `100\u{A0}km` is one word and never wraps between its halves
(M100/T100.30). Every widget that wraps holds to that;
`crates/fulgurite-shell/tests/nbsp_breaks.rs` finds them from the catalogue
and checks each.

## What you inherit and what you do not

`TextInput` and `TextArea` own selection, IME composition and clipboard
integration — see [Taking input](./input-widgets.md). A custom
text-bearing widget inherits none of it.

That is the honest shape of the cost: the framework gives you
measurement, drawing, storage and a working field. It does not give you a
second working field for free.
