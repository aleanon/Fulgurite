//! M92/T92.23 (R-g-feat-9): a widget crate with no `a11y` feature of its
//! own speaks in a graph where the core's is on.
//!
//! Red before the task, with the meter's `observe` behind a `cfg` on a
//! feature of this crate that the graph left off: the role read
//! `GenericContainer` and the value `None`.

use fulgurite::desc::NodeState;
use fulgurite::observe::accesskit::Role;
use fulgurite::widget::Widget;
use widget_ext::Meter;

// The setup, checked when this file is compiled: the core's `a11y` is on
// in the graph these tests run in.
const _: () = assert!(fulgurite::A11Y, "these tests must be built in a graph with the core's `a11y` on");

#[test]
fn a_widget_with_no_feature_of_its_own_speaks_when_the_core_does() {
    // The setup: the crate under test has no feature that could have
    // mirrored the core's (`A11Y` is asserted above, at compile time).
    let features: &[&str] = &[
        #[cfg(feature = "omit-node-count")]
        "omit-node-count",
    ];
    assert!(features.is_empty(), "widget-ext is built with its showing feature on: {features:?}");

    let meter = Meter { level: 0.25 };
    let st = [NodeState::default(); <Meter as Widget>::NODE_COUNT];
    let update = fulgurite::observe::snapshot(&meter, &st);
    let (_, node) = &update.nodes[0];
    println!(
        "speaks: a_widget_with_no_feature_of_its_own_speaks_when_the_core_does: role {:?} (GenericContainer is the silent answer), value {:?}",
        node.role(),
        node.numeric_value()
    );
    assert_eq!(node.role(), Role::Meter, "the meter published no role: its `observe` was compiled out");
    assert_eq!(node.numeric_value(), Some(0.25));
}

/// The same graph, for a widget of `fulgurite-widgets`: this crate names
/// it with its default features, so its `a11y` forward is not named by
/// anything here, and the core's is on. Until M92 this graph did not
/// compile (the seam assertion, R-g-close-6); before M48 it compiled and
/// every widget was a `GenericContainer`.
#[test]
fn a_framework_widget_speaks_without_its_own_feature_named() {
    // The literal, with every field named (R-g-widgets-8), and the two
    // ways to write a name that every build has.
    let toggle = widget_ext::muted();
    let mut other = fulgurite_widgets::Switch::<()> { on: false, ..Default::default() };
    assert_eq!(other.label(), "");
    other.set_label("Wi-Fi");
    assert_eq!(other.label(), "Wi-Fi");
    let st = [NodeState::default(); 1];
    let update = fulgurite::observe::snapshot(&toggle, &st);
    let (_, node) = &update.nodes[0];
    println!(
        "speaks: a_framework_widget_speaks_without_its_own_feature_named: role {:?}, label {:?}, toggled {:?}",
        node.role(),
        node.label(),
        node.toggled()
    );
    assert_eq!(node.role(), Role::CheckBox, "the checkbox published no role: its `observe` was compiled out");
    assert_eq!(node.label(), Some("Mute"));
    assert_eq!(toggle.label(), "Mute", "the accessor every build has does not read the name back");
}
