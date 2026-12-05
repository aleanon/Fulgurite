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
    // A saved variant other than the booted one is dropped and logged
    // (M97/T97.21, decision Q2 (b)): only the boot builds a variant. The
    // same variant restores, which is what proves the derive ran here.
    println!("the enum switch after restore: on Home = {}", matches!(fresh.page, Page::Home(_)));
    assert!(matches!(fresh.page, Page::Home(_)), "a saved variant other than the booted one replaced it");
    let home = Ui::default();
    let mut again = Ui::default();
    again.restore(&home.save());
    assert!(matches!(again.page, Page::Home(_)), "the booted variant did not survive the swap");
}

/// `include_lss!` with `crate = path` (M92/T92.94, R-g-close-44): the
/// rules are the file's, and they style the tree.
#[test]
fn a_renamed_core_includes_a_stylesheet() {
    use lightning::display::Color;
    use renamed_dep::{LIT, SHEET};
    println!("SHEET has {} rules, LIT has {} (the file: two top-level, one in `@sheet lit`)", SHEET.len(), LIT.len());
    assert_eq!(SHEET.len(), 2, "the top-level rules of ui.lss");
    assert_eq!(LIT.len(), 3, "the top-level rules and `@sheet lit`'s one");

    let mut host: Host<Tally> = Host::new(Tally::new(), 240, 160);
    host.pump();
    let (i, _) = rect(&host, "value");
    let plain = host.states[i].fg;
    host.set_stylesheet(SHEET);
    host.pump();
    let styled = host.states[i].fg;
    println!("#value's colour: {plain:?} unstyled, {styled:?} under the included sheet");
    assert_ne!(plain, styled, "setup: the rule's colour is the default, so it shows nothing");
    assert_eq!(styled, Color(0xc8, 0x1e, 0x1e, 255), "`#value {{ color: #c81e1e }}` did not reach the label");
}

/// The same file read at run time, as a dev build reads it
/// (`Program::live_lss`), lowers to the rules `include_lss!` emitted at
/// compile time in a crate that renames the core: both ways, as
/// `scripts/check_lss_coverage.sh` asks of every sheet.
#[test]
fn a_renamed_cores_sheet_reads_the_same_live() {
    let base = lightning::include_lss!(Ui, "../src/ui.lss", crate = ::lightning);
    let lit = lightning::include_lss!(Ui, "../src/ui.lss", lit, crate = ::lightning);
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/ui.lss");
    let read = fulgurite_shell::lss::load(path, None).expect("ui.lss lowers");
    let read_lit = fulgurite_shell::lss::load(path, Some("lit")).expect("ui.lss's @sheet lit lowers");
    println!("ui.lss: {} rules compiled, {} read; with `lit` {} and {}", base.len(), read.len(), lit.len(), read_lit.len());
    assert_eq!(read, base, "include_lss! and lss::load disagree on ui.lss");
    assert_eq!(read_lit, lit, "include_lss! and lss::load disagree on ui.lss's `lit` block");
    assert_eq!((base.len(), lit.len()), (2, 3), "setup: the file's two top-level rules and `lit`'s one");
}
