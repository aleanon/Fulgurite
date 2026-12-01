//! **A memo that holds a measured width keys on what it measured** —
//! M94/T94.3 (`docs/plan-review-fixes-282f4ac4.md`), closing R-h-text-4
//! and R-h-text-6 (`docs/results-review-282f4ac4.md`).
//!
//! `MeasureKey`'s rule (M45/T45.2) is that every text memo keys on the
//! measurer's generation, so a font swap re-measures. `RichText`'s word
//! widths keyed on the size and scale only: after a new generation the
//! fold matched, the widths were kept, and the words were re-placed with
//! the old face's widths.
//!
//! Each case compares a widget that lived through the change with a
//! fresh one that only ever saw the after state, and prints both.

use fulgurite::cx::TextMeasure;
use fulgurite::{App as DeriveApp, Size, StaticTree};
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
