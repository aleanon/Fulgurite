//! M92/T92.98 (R-g-api-2): a derived container may be generic. This file
//! was `fail_generic.rs`, pinned to "StaticTree does not support generic
//! or lifetime parameters"; its first struct is the finding's own case.
//!
//! What still refuses: a lifetime (`fail_lifetime.rs`) and a generic
//! enum (`fail_generic_enum.rs`).
use fulgurite::event::{EventCtx, Handlers, NodeSel};
use fulgurite::widget::Widget;
use fulgurite::reload::Reloadable;
use fulgurite::{Reloadable, StaticTree};
use fulgurite_widgets::ops::{Button, Label};
use fulgurite_widgets::{CheckBox, Tabs};

/// Generic in the handler state: one component for every application.
///
/// `Default` is written by hand here because the standard derive would
/// ask `S: Default`, and a state type need not have one (`Beta` below).
///
/// `Reloadable` follows it (a nested field's type is bounded on the
/// impl), so the component can sit in a kept subtree.
#[derive(StaticTree, Reloadable)]
#[widget(row, spacing = 4.0)]
struct Row<S: 'static> {
    #[widget_id("check")]
    check: CheckBox<S>,
    label: Label,
}

impl<S> Default for Row<S> {
    fn default() -> Self {
        Row { check: CheckBox::default(), label: Label::default() }
    }
}

/// Generic in its content, with no bound written: the derive bounds each
/// field's type itself.
#[derive(StaticTree, Default)]
#[widget(column)]
struct Panel<W> {
    title: Label,
    body: W,
}

/// A capacity is a parameter too (T92.92's field types name one).
#[derive(StaticTree, Default)]
#[widget(column)]
struct Bar<S: 'static, const N: usize> {
    tabs: Tabs<N>,
    go: Button<S>,
}

/// A where clause is carried.
#[derive(StaticTree, Default)]
#[widget(stack)]
struct Layer<W>
where
    W: Default,
{
    body: W,
}

#[derive(Default)]
struct Alpha {
    n: u32,
}
/// No `Default`: `Row<Beta>` has one all the same.
struct Beta;

/// A concrete tree holding a generic component is still exact: the
/// component's table is spliced into this one at compile time.
#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    first: Row<Alpha>,
    #[widget_id("second")]
    second: Panel<Row<Alpha>>,
    bar: Bar<Alpha, 4>,
}

fn bump(a: &mut Alpha, _: &EventCtx) {
    a.n += 1;
}

fn main() {
    // One definition, two applications' state types.
    assert_eq!(<Row<Alpha> as Widget>::NODE_COUNT, 3);
    assert_eq!(<Row<Beta> as Widget>::NODE_COUNT, 3);
    assert_eq!(<Row<Beta> as Widget>::SUB_TABLE.len(), 3);
    assert_eq!(<Row<Beta> as Widget>::SEEDS.len(), 3);
    assert_eq!(<Row<Beta> as Widget>::SEEDS[0].kind, "Row");
    assert_eq!(<Row<Beta> as Widget>::SUB_TABLE[1].wid, "check");
    assert_eq!(<Row<Beta> as Widget>::DEPTH, 2);

    // What a swap keeps crosses it: the checkbox's flag.
    let mut old = Row::<Beta>::default();
    old.check.on = true;
    let saved = old.save();
    let mut fresh = Row::<Beta>::default();
    assert!(!fresh.check.on, "setup: a fresh row is unchecked");
    fresh.restore(&saved);
    assert!(fresh.check.on, "the generic component's kept state did not cross");

    // The count follows the parameter.
    assert_eq!(<Panel<Label> as Widget>::NODE_COUNT, 3);
    assert_eq!(<Panel<Row<Beta>> as Widget>::NODE_COUNT, 5);
    assert_eq!(<Panel<Row<Beta>> as Widget>::SUB_TABLE.len(), 5);
    assert_eq!(<Panel<Row<Beta>> as Widget>::SUB_TABLE[3].wid, "check");
    assert_eq!(<Layer<Label> as Widget>::NODE_COUNT, 2);
    assert_eq!(<Bar<Alpha, 4> as Widget>::NODE_COUNT, <Bar<Alpha, 8> as Widget>::NODE_COUNT);
    let _ = Row::<Beta>::default();

    // Inside a concrete tree: 1 + 3 + (1 + 1 + 3) + 3.
    assert_eq!(<Ui as Widget>::NODE_COUNT, 12);
    assert_eq!(<Ui as Widget>::SUB_TABLE[4].wid, "second");
    assert_eq!(<Ui as Widget>::SUB_TABLE[7].wid, "check");

    // A handler written against `Alpha` is reached through the generic
    // component, by index.
    let mut ui = Ui::default();
    ui.bar.go.on_click = Some(bump);
    let go = <Ui as Widget>::NODE_COUNT - 1;
    let h = Handlers::<Alpha>::handler(&ui, NodeSel { i: go, inner: None }).expect("the button's handler");
    let mut a = Alpha { n: 0 };
    h(&mut a, &EventCtx::at(go as u32));
    assert_eq!(a.n, 1);
}
