//! **A memo that holds a measured width keys on what it measured** —
//! M94/T94.3 (`docs/plan-review-fixes-282f4ac4.md`), closing R-h-text-4
//! and R-h-text-6 (`docs/results-review-282f4ac4.md`).
//!
//! `MeasureKey`'s rule (M45/T45.2) is that every text memo keys on the
//! measurer's generation, so a font swap re-measures. `RichText`'s word
//! widths keyed on the size and scale only: after a new generation the
//! fold matched, the widths were kept, and the words were re-placed with
//! the old face's widths. `TextInput`'s placeholder width was measured
//! only on a miss of its text memo, whose key left the placeholder out,
//! so a placeholder set after the first layout stayed unmeasured.
//!
//! Each case compares a widget that lived through the change with a
//! fresh one that only ever saw the after state, and prints both.

use fulgurite::cx::TextMeasure;
use fulgurite::{App as DeriveApp, Size, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct RichUi {
    #[widget_id("rich")]
    rich: RichText,
    #[widget_id("md")]
    md: Markdown,
}

#[derive(DeriveApp, Default)]
struct RichApp {
    #[tree]
    ui: RichUi,
}

/// `k` px per character at 14 px, under generation `gen`: two of these
/// with different `k` and `gen` are two faces.
struct Face {
    k: f32,
    gen: u32,
}

impl TextMeasure for Face {
    fn measure(&mut self, t: &str, size: f32, _max_w: f32) -> Size {
        Size { w: t.chars().count() as f32 * self.k * size / 14.0, h: size }
    }
    fn generation(&self) -> u32 {
        self.gen
    }
}

fn rich_app() -> RichApp {
    let mut app = RichApp::default();
    app.ui.rich = RichText::new("alpha beta gamma");
    app.ui.md = Markdown::new("alpha **beta** gamma");
    app
}

type Placed = Vec<(f32, f32, f32)>;

fn placed(h: &Host<RichApp>) -> (Placed, Placed) {
    let p = |r: &RichText| r.placed().iter().map(|&(x, y, w)| (x, y, w)).collect();
    (p(&h.app.ui.rich), p(h.app.ui.md.rich()))
}

#[test]
fn rich_text_and_markdown_remeasure_on_a_new_measurer_generation() {
    let mut h: Host<RichApp> = Host::new(rich_app(), 600, 300);
    let mut old = Face { k: 7.0, gen: 11 };
    h.pump_with(&mut old);
    h.pump_with(&mut old);
    let before = placed(&h);
    let mut new = Face { k: 14.0, gen: 12 };
    h.invalidate_all();
    h.pump_with(&mut new);
    let after = placed(&h);

    let mut fresh: Host<RichApp> = Host::new(rich_app(), 600, 300);
    fresh.pump_with(&mut new);
    let want = placed(&fresh);
    println!("rich before {:?}\nrich after  {:?}\nrich fresh  {:?}", before.0, after.0, want.0);
    println!("md before   {:?}\nmd after    {:?}\nmd fresh    {:?}", before.1, after.1, want.1);
    assert_ne!(before.0, want.0, "setup: the two faces place the words the same");
    assert_eq!(after.0, want.0, "RichText kept widths measured under the old generation");
    assert_eq!(after.1, want.1, "Markdown kept widths measured under the old generation");
}

// ---------------------------------------------------------------------
// **R-h-text-6: a placeholder set after the first layout is measured.**
// `placeholder` was a public field; an application sets it in `update` or
// on a locale change. Its width was taken only on a miss of the text
// memo, whose key left the placeholder out, so a `Shrink` field kept the
// width of an empty one and clipped the placeholder, even across a full
// invalidate. It is set through `TextInput::set_placeholder` now, which
// clears the memo.
// ---------------------------------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column)]
struct FieldUi {
    #[widget_id("f")]
    f: TextInput<String>,
}

#[derive(DeriveApp, Default)]
struct FieldApp {
    #[tree]
    ui: FieldUi,
}

const HINT: &str = "Search the whole catalogue";

fn field_width(h: &Host<FieldApp>) -> f32 {
    let i = fulgurite::style::index_of_wid(<FieldUi as Widget>::SUB_TABLE, "f").unwrap();
    h.states[i].size.w
}

#[test]
fn a_placeholder_set_after_the_first_layout_is_measured() {
    let mut h: Host<FieldApp> = Host::new(FieldApp::default(), 400, 300);
    h.pump();
    h.pump();
    let empty = field_width(&h);
    assert!(h.app.ui.f.set_placeholder(HINT), "setup: the placeholder did not change");
    h.invalidate_all();
    h.pump();
    let later = field_width(&h);

    let mut app = FieldApp::default();
    app.ui.f.set_placeholder(HINT);
    let mut fresh: Host<FieldApp> = Host::new(app, 400, 300);
    fresh.pump();
    let from_start = field_width(&fresh);
    println!("empty {empty}, placeholder set later {later}, placeholder from the start {from_start}");
    assert!(from_start > empty, "setup: the placeholder does not widen the field");
    assert_eq!(later, from_start, "a placeholder set after the first layout was never measured");
}
