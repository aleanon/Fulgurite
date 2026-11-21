//! **A row bind reads the application's state below `std`** — M92/T92.90
//! (R-g-api-1; `docs/events-decision.md`, "A row bind is lent the state").
//!
//! A `Repeat`'s bind used to be `fn(&mut Row, usize)`, so a row's data
//! came from a global, and the `alloc` tier, where `Repeat` lives, has no
//! thread-local to make one of. The bind is lent the `#[state]` of a
//! split application now, through `App::layout_parts`, by the frame
//! driver.
//!
//! This is the two-host case on that tier: two applications of one
//! program, each on its own `fulgurite::driver::Driver` with the
//! fixture's own host parts (`embedded::Quiet`, the baked face), in one
//! thread. `fixtures/embedded` depends on the core with
//! `default-features = false`, so `cargo test -p embedded --features
//! alloc --test row_state`, which `just thumb` runs, builds the `no_std`
//! core with `alloc` and nothing of `std`. **The scratch cap is the
//! proof**, as in `tests/bind_nostd.rs`: under `std` a 1,000-byte value
//! is stored whole, and only the `no_std` body stops at 256.
//! `FULGURITE_REQUIRE_NOSTD=1` refuses the `std` answer a unified
//! workspace build would give.

use core::cell::Cell;

use embedded::face::FACE;
use embedded::{Checksum, Quiet, SURFACE};
use fulgurite::font::BakedFace;
use fulgurite::driver::{Driver, Parts};
use fulgurite::prelude::*;
use fulgurite::repeat::Repeat;
use fulgurite::{InlineText, NodeState, Style};
use fulgurite_widgets::prelude::*;

/// What the rows show, and how often the bind was asked.
#[derive(Default)]
struct Names {
    names: Vec<&'static str>,
    binds: Cell<u32>,
}

fn bind_name(row: &mut Label<String>, i: usize, s: &Names) {
    s.binds.set(s.binds.get() + 1);
    fulgurite::bind::format_into(row, format_args!("row {}", s.names.get(i).copied().unwrap_or("-")));
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    head: Label,
    #[widget_id("list")]
    list: Repeat<Label<String>, Names>,
}

#[derive(DeriveApp, Default)]
struct Named {
    #[tree]
    ui: Ui,
    #[state]
    store: Names,
}

type Drv = Driver<fulgurite::Rebuild, fulgurite::Boundaries<16>, fulgurite::NoOverlays, [fulgurite::Event; 8]>;

/// One host of the program: the application, its arrays and its driver.
struct HostOf {
    app: Named,
    st: Vec<NodeState>,
    sty: Vec<Style>,
    drv: Drv,
    input: fulgurite::event::InputState,
    palette: fulgurite::style::Palette,
    hooks: Quiet<Checksum>,
    out: Checksum,
}

impl HostOf {
    fn new(names: &[&'static str]) -> Self {
        let mut app = Named::default();
        app.store.names = names.to_vec();
        app.ui.list = Repeat::new(names.len(), 16.0, bind_name);
        let sty = fulgurite::pass::default_styles(&app.ui);
        let mut h = HostOf {
            app,
            st: vec![NodeState::default(); Ui::NODE_COUNT],
            sty,
            drv: Drv::default(),
            input: Default::default(),
            palette: fulgurite::style::Palette::LIGHT,
            hooks: Quiet::default(),
            out: Checksum::default(),
        };
        h.frame();
        h
    }

    fn frame(&mut self) {
        let mut face: BakedFace = FACE;
        let parts = Parts {
            app: &mut self.app,
            styles: &mut self.sty,
            states: &mut self.st,
            input: &mut self.input,
            palette: &mut self.palette,
            size: SURFACE,
            scale: 1.0,
            insets: [0; 4],
        };
        self.drv.frame(parts, &mut self.hooks, 16.0, &mut face, &mut self.out);
    }

    fn rows(&self) -> Vec<String> {
        let l = &self.app.ui.list;
        (0..l.window_len().min(l.count)).map(|k| l.instance(k).as_str().to_owned()).collect()
    }
}

fn required() -> bool {
    std::env::var("FULGURITE_REQUIRE_NOSTD").is_ok_and(|v| v == "1")
}

#[test]
fn two_hosts_of_one_program_show_their_own_rows_below_std() {
    // Which core this is: the `no_std` scratch stops a long value at 256.
    let mut probe: Label<InlineText<1024>> = Label::default();
    fulgurite::bind::format_into(&mut probe, format_args!("{:x<1000}", ""));
    let stored = probe.as_str().len();
    println!("the core's bind scratch stored {stored} of 1000: the {} core", if stored == 256 { "no_std" } else { "std" });
    if required() {
        assert_eq!(stored, 256, "FULGURITE_REQUIRE_NOSTD=1, and the core this linked has std");
    }

    let mut a = HostOf::new(&["ada", "bo"]);
    let mut b = HostOf::new(&["cy", "di", "ed"]);
    assert_eq!(b.rows(), ["row cy", "row di", "row ed"], "setup: host B did not draw its own rows");

    // B writes, and A is made to bind again after it: a clean repeater
    // under `Boundaries` is not laid out, so the count is asserted.
    b.app.store.names[0] = "cyd";
    b.drv.invalidate_all();
    b.frame();
    assert_eq!(b.rows()[0], "row cyd", "setup: host B's write was not drawn");
    let before = a.app.store.binds.get();
    a.drv.invalidate_all();
    a.frame();
    let again = a.app.store.binds.get() - before;
    println!("host A bound {again} rows again (bound: at least its 2), and shows {:?}", a.rows());
    assert!(again >= 2, "setup: host A did not bind again after host B wrote ({again} binds)");
    assert_eq!(a.rows(), ["row ada", "row bo"], "host A's rows are not its own");
}
