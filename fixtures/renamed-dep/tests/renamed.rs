//! **The derives expand in a crate that names the core `lightning`** —
//! M92/T92.25 (R-g-trait-13). Compiling this file is most of the test:
//! before `crate = path`, every derive in `src/lib.rs` failed on
//! `::fulgurite`, a crate this package does not name. The rest shows the
//! expansions are the real ones, by using what each emits.

use fulgurite_shell::Host;
use lightning::reload::Reloadable as _;
use lightning::style::index_of_wid;
use lightning::widget::Widget;
use renamed_dep::{Kept, Page, Tally, Ui};

fn rect(host: &Host<Tally>, wid: &str) -> (usize, [f32; 4]) {
    let i = index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap_or_else(|| panic!("#{wid} is not on the table"));
    let s = &host.states[i];
    (i, [s.pos.x, s.pos.y, s.size.w, s.size.h])
}

/// `StaticTree` on a struct, a generic struct and an enum; `App` with a
/// format binding, a value binding and `after_update`.
#[test]
fn a_renamed_core_derives_a_tree_and_an_application() {
    // The table the derive spliced: the root, the stepper and its two
    // leaves, the page switch and its two variants' nodes, the toggle.
    let n = <Ui as Widget>::NODE_COUNT;
    println!("Ui::NODE_COUNT = {n}; ids: value {:?}, inc {:?}, page {:?}, on {:?}",
        index_of_wid(<Ui as Widget>::SUB_TABLE, "value"),
        index_of_wid(<Ui as Widget>::SUB_TABLE, "inc"),
        index_of_wid(<Ui as Widget>::SUB_TABLE, "page"),
        index_of_wid(<Ui as Widget>::SUB_TABLE, "on"));
    assert!(n >= 7, "the table has {n} nodes (want at least 7): a derive emitted less than its tree");

    let mut host: Host<Tally> = Host::new(Tally::new(), 240, 160);
    host.pump();
    let (_, [x, y, w, h]) = rect(&host, "inc");
    assert!(w > 0.0 && h > 0.0, "setup: #inc has no box ({w} x {h}), so a click on it would land nowhere");
    let before = host.app.settled;
    host.click(x + w / 2.0, y + h / 2.0);
    host.pump();
    println!(
        "after one click on #inc: count {}, label {:?}, toggle on {}, after_update ran {} times",
        host.app.count,
        host.app.ui.stepper.value.text.get(),
        host.app.ui.on.on,
        host.app.settled - before
    );
    assert_eq!(host.app.count, 1, "the click did not land on the button the derive placed");
    assert_eq!(host.app.ui.stepper.value.text.get().as_str(), "1 clicks", "the format binding did not write the label");
    assert!(host.app.ui.on.on, "the value binding did not write the toggle");
    assert!(host.app.settled > before, "`#[app(after_update = ..)]` was not called");
}

/// `Reloadable` on a struct, on a tree and on an enum switch.
#[test]
fn a_renamed_core_derives_reloadable() {
    let old = Kept { n: 7, scratch: 9 };
    let saved = old.save();
    let mut next = Kept::default();
    next.restore(&saved);
    println!("Kept {{ n: 7, scratch: 9 }} across save and restore: n {}, scratch {}", next.n, next.scratch);
    assert_eq!((next.n, next.scratch), (7, 0), "`keep` carries and `fresh` does not");

    let ui = Ui { page: Page::Settings(Default::default()), ..Ui::default() };
    let saved = ui.save();
    let mut fresh = Ui::default();
    assert!(matches!(fresh.page, Page::Home(_)), "setup: a fresh tree starts on Home");
    fresh.restore(&saved);
    println!("the enum switch after restore: on Settings = {}", matches!(fresh.page, Page::Settings(_)));
    assert!(matches!(fresh.page, Page::Settings(_)), "the enum's active variant did not survive the swap");
}
