//! **A derived component, generic in the application's state** —
//! M92/T92.98 (R-g-api-2).
//!
//! `#[derive(StaticTree)]` refused every generic struct, so a derived
//! composite holding a `Button<S>` named one application's state type and
//! could not be reused by another. The derive's own acceptance is pinned
//! in `crates/fulgurite-macros/tests/ui/pass_generic.rs`; this file is
//! the assembly: one component definition, hosted by two applications
//! with different state types, clicked in each.
//!
//! A generic struct's tables cannot be exact arrays (a length may not
//! depend on a type parameter), so they are built padded and published
//! through `fulgurite::widget::Fitted`. Three things that could go wrong
//! there are held here: the tables a **root** reads at run time are the
//! same entries a concrete twin's are; the frame is the same; and a
//! handler is found through the generic component's index arithmetic.

use fulgurite::event::EventCtx;
use fulgurite::prelude::*;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::Event;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

/// The component: a stepper, for any state.
#[derive(StaticTree)]
#[widget(row, spacing = 4.0)]
struct Stepper<S: 'static> {
    #[widget_id("less")]
    less: Button<S>,
    #[widget_id("value")]
    value: Label<String>,
    #[widget_id("more")]
    more: Button<S>,
}

impl<S> Default for Stepper<S> {
    fn default() -> Self {
        let mut s = Stepper { less: Button::default(), value: Label::default(), more: Button::default() };
        s.less.label = "-";
        s.more.label = "+";
        s
    }
}

/// The same tree with the parameter written out: the twin the generic
/// one is compared with.
#[derive(StaticTree)]
#[widget(row, spacing = 4.0)]
struct StepperOfVolume {
    #[widget_id("less")]
    less: Button<Volume>,
    #[widget_id("value")]
    value: Label<String>,
    #[widget_id("more")]
    more: Button<Volume>,
}

impl Default for StepperOfVolume {
    fn default() -> Self {
        let mut s =
            StepperOfVolume { less: Button::default(), value: Label::default(), more: Button::default() };
        s.less.label = "-";
        s.more.label = "+";
        s
    }
}

// ---- application one: a volume, in tenths --------------------------------

#[derive(Default)]
struct Volume {
    tenths: i32,
}

/// The component is the tree's **root**, so the passes read its own
/// tables at run time: the fitted ones.
#[derive(DeriveApp, Default)]
struct VolumeApp {
    #[tree]
    ui: Stepper<Volume>,
    #[state]
    #[bind(ui.value, tenths, "{} tenths")]
    v: Volume,
}

#[derive(DeriveApp, Default)]
struct VolumeTwin {
    #[tree]
    ui: StepperOfVolume,
    #[state]
    #[bind(ui.value, tenths, "{} tenths")]
    v: Volume,
}

// ---- application two: a page, in a different state type -------------------

#[derive(Default)]
struct Reader {
    page: u32,
    turned: u32,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 6.0)]
struct ReaderUi {
    title: Label,
    #[widget_id("pager")]
    pager: Stepper<Reader>,
}

#[derive(DeriveApp, Default)]
struct ReaderApp {
    #[tree]
    ui: ReaderUi,
    #[state]
    #[bind(ui.pager.value, page, "page {}")]
    r: Reader,
}

fn sheet() -> Vec<Rule> {
    vec![
        Rule::new(Selector::Kind("button"), Patch::new().width(Length::Fixed(30.0)).height(Length::Fixed(24.0))),
        Rule::new(Selector::Id("value"), Patch::new().width(Length::Fixed(90.0))),
    ]
}

fn centre<A: fulgurite::event::App>(h: &Host<A>, i: usize) -> (f32, f32) {
    let s = h.states[i];
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

fn click<A: fulgurite::event::App>(h: &mut Host<A>, i: usize) {
    let (x, y) = centre(h, i);
    h.post(Event::down(x, y));
    h.post(Event::up(x, y));
    h.pump();
}

#[test]
fn one_component_serves_two_state_types() {
    // Application one.
    let mut vol = VolumeApp::default();
    vol.ui.less.on_click = Some(|v: &mut Volume, _: &EventCtx| v.tenths -= 1);
    vol.ui.more.on_click = Some(|v: &mut Volume, _: &EventCtx| v.tenths += 1);
    let mut h: Host<VolumeApp> = Host::new(vol, 320, 120);
    h.set_stylesheet(&sheet());
    h.pump();
    let more = fulgurite::style::index_of_wid(<Stepper<Volume> as Widget>::SUB_TABLE, "more").expect("more");
    assert_eq!(more, 3, "setup: the root's table is its own entry and three leaves");
    assert!(h.states[more].size.w > 0.0, "setup: the button was laid out");
    click(&mut h, more);
    click(&mut h, more);
    click(&mut h, 1);
    assert_eq!(h.app.v.tenths, 1, "two presses on `more` and one on `less`");
    assert_eq!(h.app.ui.value.as_str(), "1 tenths");

    // Application two: the same component, another state type, nested.
    let mut rd = ReaderApp::default();
    rd.ui.pager.more.on_click = Some(|r: &mut Reader, _: &EventCtx| {
        r.page += 1;
        r.turned += 1;
    });
    let mut h2: Host<ReaderApp> = Host::new(rd, 320, 120);
    h2.set_stylesheet(&sheet());
    h2.pump();
    let pager = fulgurite::style::index_of_wid(<ReaderUi as Widget>::SUB_TABLE, "pager").expect("pager");
    click(&mut h2, pager + more);
    assert_eq!((h2.app.r.page, h2.app.r.turned), (1, 1), "the press reached the reader's handler");
    assert_eq!(h2.app.ui.pager.value.as_str(), "page 1");
}

/// The fitted tables hold what an exact array would, and the frame drawn
/// from them is the frame the concrete twin draws.
#[test]
fn a_generic_root_reads_the_tables_its_concrete_twin_does() {
    let g = <Stepper<Volume> as Widget>::SUB_TABLE;
    let c = <StepperOfVolume as Widget>::SUB_TABLE;
    println!("generic table: {} entries; twin: {}", g.len(), c.len());
    assert_eq!(g.len(), c.len());
    assert_eq!(g.len(), <Stepper<Volume> as Widget>::NODE_COUNT);
    for (k, (a, b)) in g.iter().zip(c).enumerate() {
        assert_eq!(
            (a.first_child, a.parent, a.next_sibling, a.child_count, a.wid, a.flags),
            (b.first_child, b.parent, b.next_sibling, b.child_count, b.wid, b.flags),
            "entry {k} differs from the concrete twin's"
        );
    }
    let gs = <Stepper<Volume> as Widget>::SEEDS;
    let cs = <StepperOfVolume as Widget>::SEEDS;
    assert_eq!(gs.len(), cs.len());
    assert_eq!(gs[0].kind, "Stepper");
    for k in 1..gs.len() {
        assert_eq!(gs[k].kind, cs[k].kind, "seed {k}");
    }

    let frame = |hash: &mut u64, generic: bool| {
        if generic {
            let mut h: Host<VolumeApp> = Host::new(VolumeApp::default(), 320, 120);
            h.set_stylesheet(&sheet());
            h.pump();
            h.pump();
            *hash = h.list.hash_from(0);
            h.list.len()
        } else {
            let mut h: Host<VolumeTwin> = Host::new(VolumeTwin::default(), 320, 120);
            h.set_stylesheet(&sheet());
            h.pump();
            h.pump();
            *hash = h.list.hash_from(0);
            h.list.len()
        }
    };
    let (mut hg, mut hc) = (0, 0);
    let (ng, nc) = (frame(&mut hg, true), frame(&mut hc, false));
    println!("generic frame {hg:#018x} ({ng} commands); twin {hc:#018x} ({nc} commands)");
    assert!(ng >= 5, "setup: the frame drew something ({ng} commands)");
    assert_eq!(hg, hc, "the generic component's frame differs from its concrete twin's");
}
