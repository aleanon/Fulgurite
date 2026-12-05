//! **The role table** — M54/T54.0 (`docs/plan-a11y-platform.md` §0
//! rule 2, R15-F3).
//!
//! One row per `Node` impl in this crate, every row built in one tree,
//! laid out, and read back **from the emitted `accesskit::Node`** — never
//! from the widget's type, because a check that reads the type cannot see
//! a widget that forgot to publish (the review deleted `Toggle::observe`'s
//! `set_role` and the whole suite stayed green).
//!
//! Each row states what a screen reader should be told: the role, whether
//! the control carries a name when it is built with one, and — for the
//! toggles, built in both states — the `toggled` value. The table prints
//! one line per row, then `rows checked: n / Node impls: m`, where `m` is
//! counted from this crate's source, so a new widget without a row fails
//! [`every_node_impl_has_a_row`] by name.
#![cfg(feature = "a11y")]

use std::collections::{BTreeMap, BTreeSet};

use fulgurite::observe::accesskit::{Role, Toggled};
use fulgurite::observe::{emit_root, AkNode, NodeId};
use fulgurite::widget::Widget;
use fulgurite::{pass, Constraints};

mod catalogue;
use catalogue::{build, Ui};

/// What one row must report. `impl_name` is the `impl Node for X` it
/// covers, so the coverage check compares names, not counts.
struct Row {
    wid: &'static str,
    impl_name: &'static str,
    role: Role,
    /// Built with a name, so the node must carry a non-empty one.
    named: bool,
    toggled: Option<Toggled>,
}

const fn row(wid: &'static str, impl_name: &'static str, role: Role, named: bool) -> Row {
    Row { wid, impl_name, role, named, toggled: None }
}

const fn toggle(wid: &'static str, role: Role, on: bool) -> Row {
    Row {
        wid,
        impl_name: "Toggle",
        role,
        named: true,
        toggled: Some(if on { Toggled::True } else { Toggled::False }),
    }
}

/// The table. `GenericContainer` appears only where a widget carries no
/// meaning of its own, and [`GENERIC_BOUND`] lists them, so the choice is
/// visible rather than a default nobody overrode.
// ANCHOR: rows
const ROWS: &[Row] = &[
    row("Label", "Label", Role::Label, false),
    // M80/T80.4: a label a reader can select; it announces as one.
    row("Selectable", "Selectable", Role::Label, false),
    row("Button", "Button", Role::Button, true),
    row("Fixed", "Fixed", Role::GenericContainer, false),
    row("Spacer", "Spacer", Role::GenericContainer, false),
    toggle("CheckBox-off", Role::CheckBox, false),
    toggle("CheckBox-on", Role::CheckBox, true),
    toggle("Switch-off", Role::Switch, false),
    toggle("Switch-on", Role::Switch, true),
    toggle("Radio-off", Role::RadioButton, false),
    toggle("Radio-on", Role::RadioButton, true),
    row("Slider", "Slider", Role::Slider, true),
    row("TextInput", "TextInput", Role::TextInput, true),
    row("TextArea", "TextArea", Role::MultilineTextInput, true),
    row("Image", "Image", Role::Image, true),
    // M84/T84.8: a video, which toggles and seeks for a reader, and its
    // track, a slider over the played fraction.
    row("Video", "Video", Role::Video, true),
    row("video-track", "SeekTrack", Role::Slider, true),
    row("ScrollView", "ScrollView", Role::ScrollView, false),
    row("Select", "Select", Role::ComboBox, true),
    row("Popup", "Popup", Role::GenericContainer, false),
    row("Glass", "Glass", Role::GenericContainer, false),
    row("NumberInput", "NumberInput", Role::SpinButton, true),
    row("RangeSlider", "RangeSlider", Role::Slider, true),
    row("SearchField", "SearchField", Role::SearchInput, true),
    row("OptionList", "OptionList", Role::ListBox, false),
    row("PickList", "Chooser", Role::ComboBox, true),
    row("Combobox", "Chooser", Role::ComboBox, true),
    // A menu runs a command and holds no value (M57/B23).
    row("Menu", "Chooser", Role::Menu, true),
    row("ProgressBar", "ProgressBar", Role::ProgressIndicator, false),
    row("Spinner", "Spinner", Role::ProgressIndicator, false),
    row("Skeleton", "Skeleton", Role::GenericContainer, false),
    row("BarChart", "Chart", Role::Figure, false),
    row("LineChart", "Chart", Role::Figure, false),
    row("PieChart", "Chart", Role::Figure, false),
    // A grid of cells: swatches, days, clock marks, files (M57/A17).
    row("Pad", "Pad", Role::Grid, false),
    row("ColorPicker", "Picker", Role::ComboBox, true),
    row("DatePicker", "Picker", Role::ComboBox, true),
    row("TimePicker", "Picker", Role::ComboBox, true),
    row("FilePicker", "Picker", Role::ComboBox, true),
    row("SplitPane", "SplitPane", Role::Splitter, true),
    row("Collapsible", "Collapsible", Role::DisclosureTriangle, true),
    row("PaneGrid", "PaneGrid", Role::Group, true),
    row("Tabs", "Strip", Role::TabList, false),
    row("BottomNav", "Strip", Role::TabList, false),
    row("NavigationRail", "Strip", Role::TabList, false),
    row("AppBar", "AppBar", Role::Banner, false),
    row("PullToRefresh", "PullToRefresh", Role::GenericContainer, false),
    row("Card", "Card", Role::Group, false),
    // M85/T85.2: a box that offsets its child; the child speaks.
    row("Pin", "Pin", Role::GenericContainer, false),
    // M85/T85.4: a box told when it enters the view; the child speaks.
    row("Pop", "Pop", Role::GenericContainer, false),
    // M90/T90.4: a wrapper that claims a context menu; its content
    // speaks, and it publishes `ShowContextMenu`.
    row("ContextMenu", "ContextMenu", Role::GenericContainer, false),
    // M90/T90.4: a context menu's rows, its labels as the value.
    row("CommandList", "CommandList", Role::Menu, false),
    // M90/T90.5: the drawn menu bar, its titles as the value and one
    // MenuItem child each.
    row("MenuBar", "MenuBar", Role::MenuBar, false),
    row("Toast", "Toast", Role::Status, false),
    // M97/T97.7 (Q12): a closable toast's ×, the node after the toast's.
    row("Toast+1", "ToastClose", Role::Button, true),
    row("Tooltip", "Tooltip", Role::Group, false),
    row("Modal", "Veil", Role::Dialog, false),
    row("Sheet", "Veil", Role::Dialog, false),
    row("Drawer", "Veil", Role::Dialog, false),
    row("Pagination", "Pagination", Role::ListBox, false),
    row("Tree", "Tree", Role::Tree, false),
    row("DataGrid", "DataGrid", Role::Grid, false),
    row("RichText", "RichText", Role::Paragraph, false),
    row("Markdown", "Markdown", Role::Paragraph, false),
    // M87/T87.3: the same impl with links that activate; each link is a
    // `Link` child (`a_linked_markdown_publishes_its_links`).
    row("LinkedMarkdown", "Markdown", Role::Paragraph, false),
    row("RichTextEditor", "RichTextEditor", Role::TextInput, true),
    row("PaintBox", "PaintBox", Role::Canvas, false),
    // M82/T82.8: text at an angle is still text a reader hears.
    row("VectorText", "VectorText", Role::Label, false),
    row("Divider", "Divider", Role::GenericContainer, false),
    row("Badge", "Badge", Role::Label, false),
    // M91/R-l-14: a focusable control, named by its text (a static tag
    // is a `Badge`).
    row("Chip", "Chip", Role::Button, true),
    row("Labelled", "Labelled", Role::Label, false),
    row("Avatar", "Avatar", Role::Image, false),
    row("Icon", "Icon", Role::Image, false),
    // M83/T83.6: a picture a shader draws, named by its author. Only in a
    // build with the widgets' `shader`; see FEATURE_GATED.
    #[cfg(feature = "shader")]
    row("ShaderView", "ShaderView", Role::Image, true),
];
// ANCHOR_END: rows

/// **`impl Node for` names that exist only under a feature** — M83/T83.6
/// (`docs/plan-gpu-extension.md`, second review M4). [`node_impls`] reads
/// source text and cannot see a `cfg`, so a gated widget's impl is counted
/// in every build while its row exists only in the build that has it. A
/// name here is excused from `missing` while its feature is off, and must
/// have a row when it is on: `just test` runs this file with `a11y` alone
/// and with `a11y,shader`, so each direction is checked.
const FEATURE_GATED: &[(&str, &str)] = &[("ShaderView", "shader")];

/// Whether this build has `feature` — every name [`FEATURE_GATED`] uses,
/// and nothing else, so a misspelt feature is a failure rather than an
/// excuse that never expires.
fn feature_on(feature: &str) -> bool {
    match feature {
        "shader" => cfg!(feature = "shader"),
        other => panic!("FEATURE_GATED names a feature this test does not know: {other:?}"),
    }
}

/// The kinds that report `GenericContainer` on purpose: a box with a
/// fixed size, a gap, a picker's cell pad (its trigger carries the
/// combo box), two wrappers that add paint and no meaning, a loading
/// placeholder, a gesture wrapper around content that has its own, and a
/// divider, which is decoration (M48/T48.6 decided it and
/// `fulgurite-agent/tests/tree_fields.rs` allows it by name), a
/// pin, which only offsets its child (M85/T85.2), and a pop, which only
/// hears when its child enters the view (M85/T85.4), and a context
/// menu's wrapper, whose content speaks (M90/T90.4).
const GENERIC_BOUND: &[&str] = &[
    "Fixed", "Spacer", "Popup", "Glass", "Skeleton", "Pad", "PullToRefresh", "Divider", "Pin",
    "Pop", "ContextMenu",
];

/// Lay the tree out and emit it; every node keyed by its author id.
fn snapshot(ui: &mut Ui) -> BTreeMap<&'static str, AkNode> {
    let styles = pass::default_styles(ui);
    let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
    pass::layout(ui, &styles, &mut st, Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 20000.0 });
    let table = <Ui as Widget>::SUB_TABLE;
    let id = |i: usize| (i + 1) as u64;
    let mut out: Vec<(NodeId, AkNode)> = Vec::new();
    emit_root(table, &*ui, &st, &id, &mut out);
    let by_id: BTreeMap<u64, AkNode> = out.into_iter().map(|(i, n)| (i.0, n)).collect();
    let mut m = BTreeMap::new();
    for r in ROWS {
        let i = at_wid(table, r.wid).unwrap_or_else(|| panic!("setup: no #{}", r.wid));
        let n = by_id.get(&(i as u64 + 1)).unwrap_or_else(|| panic!("#{} was not emitted", r.wid));
        m.insert(r.wid, n.clone());
    }
    m
}

/// `#id`, or `id+k` for a part with no id of its own `k` nodes after it
/// (a toast's ×, M97/T97.7).
fn at_wid(table: &[fulgurite::desc::NodeDesc], wid: &str) -> Option<usize> {
    match wid.split_once('+') {
        Some((id, k)) => fulgurite::style::index_of_wid(table, id).map(|i| i + k.parse::<usize>().unwrap()),
        None => fulgurite::style::index_of_wid(table, wid),
    }
}

fn describe(r: &Row, n: &AkNode) -> String {
    format!(
        "{:<15} role={:?} label={:?} toggled={:?}",
        r.wid,
        n.role(),
        n.label().filter(|l| !l.is_empty()),
        n.toggled()
    )
}

/// The `impl Node for X` names in this crate's source.
fn node_impls() -> BTreeSet<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut names = BTreeSet::new();
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().and_then(|x| x.to_str()) != Some("rs") {
            continue;
        }
        for line in std::fs::read_to_string(&p).unwrap().lines() {
            let t = line.trim_start();
            if !t.starts_with("impl") {
                continue;
            }
            if let Some(k) = t.find(" Node for ") {
                let rest = &t[k + " Node for ".len()..];
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                names.insert(name);
            }
        }
    }
    names
}

#[test]
fn every_node_impl_has_a_row() {
    let impls = node_impls();
    let covered: BTreeSet<String> = ROWS.iter().map(|r| r.impl_name.to_string()).collect();
    println!("rows checked: {} / Node impls: {} ({} covered)", ROWS.len(), impls.len(), covered.len());
    // A gated impl whose feature is off has no row in this build (M83/T83.6).
    let excused: Vec<&str> =
        FEATURE_GATED.iter().filter(|(_, f)| !feature_on(f)).map(|(n, _)| *n).collect();
    println!("feature-gated impls excused in this build: {excused:?} (of {:?})", FEATURE_GATED);
    let missing: Vec<_> = impls.difference(&covered).filter(|n| !excused.contains(&n.as_str())).collect();
    let stale: Vec<_> = covered.difference(&impls).collect();
    assert!(impls.len() > 30, "setup: only {} `impl Node for` found in src/ -- the scan is broken", impls.len());
    assert!(missing.is_empty(), "Node impls with no row in the table: {missing:?}");
    assert!(stale.is_empty(), "rows naming no Node impl in src/: {stale:?}");
}

/// **The feature seam, read back** — M54/T54.1 (§2.1). `just test` runs
/// this file with `--features a11y` alone as well as under the
/// workspace's `observe`: a toggle must report `CheckBox` either way. A
/// build whose widgets did not publish would read `GenericContainer`.
#[test]
fn a_toggle_reads_back_as_a_checkbox() {
    let mut ui = build();
    let nodes = snapshot(&mut ui);
    let n = &nodes["CheckBox-on"];
    println!(
        "CheckBox-on role={:?} toggled={:?} (core a11y {}, observe {})",
        n.role(),
        n.toggled(),
        fulgurite::A11Y,
        fulgurite::OBSERVE
    );
    assert_eq!(n.role(), Role::CheckBox, "a toggle reports {:?}", n.role());
    assert_eq!(n.toggled(), Some(Toggled::True));
}

#[test]
fn every_widget_publishes_its_role_name_and_state() {
    let mut ui = build();
    let nodes = snapshot(&mut ui);
    let mut bad = Vec::new();
    let mut generic = Vec::new();
    for r in ROWS {
        let n = &nodes[r.wid];
        println!("{}", describe(r, n));
        if n.role() == Role::GenericContainer {
            generic.push(r.wid);
        }
        if n.role() != r.role {
            bad.push(format!("{}: role {:?}, want {:?}", r.wid, n.role(), r.role));
        }
        if r.named && n.label().is_none_or(str::is_empty) {
            bad.push(format!("{}: built with a name and reports none", r.wid));
        }
        if r.toggled.is_some() && n.toggled() != r.toggled {
            bad.push(format!("{}: toggled {:?}, want {:?}", r.wid, n.toggled(), r.toggled));
        }
    }
    println!("GenericContainer kinds: {} (bound {}) {generic:?}", generic.len(), GENERIC_BOUND.len());
    println!("rows checked: {} / Node impls: {}", ROWS.len(), node_impls().len());
    for g in &generic {
        if !GENERIC_BOUND.contains(g) {
            bad.push(format!("{g}: GenericContainer, and not in the explicit list"));
        }
    }
    assert!(bad.is_empty(), "{} row(s) wrong:\n  {}", bad.len(), bad.join("\n  "));
}

/// **The node a reader lands on carries the name** — M94/T94.20,
/// R-h-text-7. The check above reads the row's own node, and a composite
/// whose focus goes to a part inside it passed with the name on a node
/// that never takes focus: `SearchField::set_label` named the pill while
/// its focusable field, the node a screen reader announces on Tab, stayed
/// unnamed. For every row built with a name, every focusable node in its
/// subtree must carry one.
#[test]
fn the_focusable_node_of_a_named_control_carries_the_name() {
    let mut ui = build();
    let styles = pass::default_styles(&ui);
    let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
    pass::layout(&mut ui, &styles, &mut st, Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 20000.0 });
    let table = <Ui as Widget>::SUB_TABLE;
    let id = |i: usize| (i + 1) as u64;
    let mut out: Vec<(NodeId, AkNode)> = Vec::new();
    emit_root(table, &ui, &st, &id, &mut out);
    let by_id: BTreeMap<u64, AkNode> = out.into_iter().map(|(i, n)| (i.0, n)).collect();
    let (mut bad, mut checked) = (Vec::new(), 0);
    for r in ROWS.iter().filter(|r| r.named) {
        let i = at_wid(table, r.wid).unwrap_or_else(|| panic!("setup: no #{}", r.wid));
        let control = by_id.get(&(i as u64 + 1)).and_then(|n| n.label().map(str::to_string));
        for k in fulgurite::style::subtree_range(table, i) {
            if table[k].flags & fulgurite::NodeDesc::FOCUSABLE == 0 {
                continue;
            }
            checked += 1;
            let label = by_id.get(&(k as u64 + 1)).and_then(|n| n.label().map(str::to_string)).filter(|l| !l.is_empty());
            if k != i {
                println!("{:<15} focus at part {k} ({:?}): label {label:?}", r.wid, table[k].wid);
            }
            if label.is_none() {
                bad.push(format!("{}: its focusable node {k} ({:?}) has no name", r.wid, table[k].wid));
            }
            // **A combo box's parts take the control's name, not what they
            // show** (M94/T94.20, R-h-close-34): a `Select`'s trigger
            // published its chosen option as its name. (A video's play
            // button and track are named for what they do, and are not
            // held to the control's.)
            if r.role == Role::ComboBox && k != i && label != control {
                bad.push(format!(
                    "{}: its focusable node {k} ({:?}) is named {label:?}, not the control's {control:?}",
                    r.wid, table[k].wid
                ));
            }
        }
    }
    println!("focusable nodes checked under named rows: {checked}");
    // What the trigger shows is still published, as its value.
    let t = fulgurite::style::index_of_wid(table, "select-trigger").expect("setup: a Select's trigger");
    let trigger = &by_id[&(t as u64 + 1)];
    println!("select-trigger: label {:?}, value {:?}", trigger.label(), trigger.value());
    if trigger.value() != Some("option 0") {
        bad.push(format!("select-trigger: value {:?}, want the option it shows, \"option 0\"", trigger.value()));
    }
    assert!(checked > 20, "setup: only {checked} focusable nodes found under named rows");
    assert!(bad.is_empty(), "{} focusable node(s) unnamed:\n  {}", bad.len(), bad.join("\n  "));
}

/// **The name check reads the node** — M54/T54.3's accept direction. A
/// control built with an empty label is reported unnamed, not passed:
/// the check is on what was emitted, not on the row's `named` flag.
#[test]
fn a_control_built_without_a_name_is_reported_unnamed() {
    let mut ui = build();
    ui.slider.set_label("");
    let nodes = snapshot(&mut ui);
    let n = &nodes["Slider"];
    println!("Slider built with label \"\": role={:?} label={:?}", n.role(), n.label());
    assert_eq!(n.role(), Role::Slider, "setup: the slider is still a slider");
    assert!(n.label().is_none_or(str::is_empty), "an empty label was published as a name");
}

/// The requests a platform sends for each action a node publishes, mapped
/// by **the window's own** `fulgurite::observe::action_of` (M92/T92.96,
/// R-g-close-37). This test kept a copy of the mapping until then, so an
/// action the copy routed and the window dropped passed here. A
/// `SetValue` is sent twice: as a number, and as the text a spin button
/// publishes as its value, which is how a platform may send it.
fn requests(a: fulgurite::observe::accesskit::Action, node: u64) -> Vec<fulgurite::observe::accesskit::ActionRequest> {
    use fulgurite::observe::accesskit::{Action as Ak, ActionData, ActionRequest, NodeId, TreeId};
    let req = |data| ActionRequest { action: a, target_tree: TreeId::ROOT, target_node: NodeId(node), data };
    match a {
        // A value no row starts at, inside every row's range.
        Ak::SetValue => vec![req(Some(ActionData::NumericValue(0.5))), req(Some(ActionData::Value("0.5".into())))],
        _ => vec![req(None)],
    }
}

/// **Every action a node publishes is handled** — M54/T54.4 (§0 rule 3).
///
/// A node that announces `Increment` and ignores it is worse than one that
/// announces nothing: the screen reader says the control can be adjusted,
/// and it cannot. Each published action is dispatched as
/// `Event::Action` on a fresh catalogue, from the row's own node, and must
/// come back handled; the request is mapped by the window's own
/// `action_of` ([`requests`]). Prints `published: p, handled: h` per row that
/// publishes any, against the bound `h == p`.
#[test]
fn every_published_action_is_handled() {
    use fulgurite::observe::accesskit::Action as Ak;
    const ALL: [Ak; 12] = [
        Ak::Click,
        Ak::Increment,
        Ak::Decrement,
        Ak::SetValue,
        Ak::Expand,
        Ak::Collapse,
        Ak::Focus,
        Ak::ShowContextMenu,
        Ak::ScrollDown,
        Ak::ScrollUp,
        Ak::ScrollRight,
        Ak::ScrollLeft,
    ];
    let table = <Ui as Widget>::SUB_TABLE;
    let (mut total_p, mut total_h) = (0, 0);
    let mut bad = Vec::new();
    for r in ROWS {
        let nodes = snapshot(&mut build());
        let published: Vec<Ak> = ALL.iter().copied().filter(|a| nodes[r.wid].supports_action(*a)).collect();
        if published.is_empty() {
            continue;
        }
        let i = at_wid(table, r.wid).unwrap();
        let mut handled = Vec::new();
        for a in &published {
            let mut all = true;
            for req in requests(*a, i as u64 + 1) {
                let Some((_, action)) = fulgurite::observe::action_of(&req) else {
                    println!("{:<15} {a:?} with {:?}: the window maps it to nothing", r.wid, req.data);
                    all = false;
                    continue;
                };
                let mut app = catalogue::CatApp { ui: build() };
                let styles = pass::default_styles(&app.ui);
                let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
                pass::layout(&mut app.ui, &styles, &mut st, Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 20000.0 });
                let mut input = fulgurite::event::InputState::default();
                let ev = fulgurite::Event::Action { node: i as u32, action };
                all &= pass::dispatch(&mut app, &styles, &mut st, &mut input, &ev);
            }
            if all {
                handled.push(*a);
            }
        }
        println!("{:<15} published: {} {:?}, handled: {}", r.wid, published.len(), published, handled.len());
        total_p += published.len();
        total_h += handled.len();
        if handled.len() != published.len() {
            let missed: Vec<_> = published.iter().filter(|a| !handled.contains(a)).collect();
            bad.push(format!("{}: handled {} / published {} -- not handled: {missed:?}", r.wid, handled.len(), published.len()));
        }
    }
    println!("all rows: published: {total_p}, handled: {total_h} (bound: equal)");
    assert!(total_p >= 20, "setup: only {total_p} actions published across the catalogue");
    assert!(bad.is_empty(), "{} row(s) publish what they do not handle:\n  {}", bad.len(), bad.join("\n  "));
}

/// **A `LinkedMarkdown` publishes each link as a `Link` child** — M87/T87.3:
/// the link's text as its label, the bounds of its first word (inside the
/// paragraph's), a `Click` action, and the instance id `instance_id(id, n,
/// 0)` — which is what lets the agent's `~=` address a link at all, since
/// the paragraph itself is one value. A plain `Markdown` publishes none.
/// Injection (recorded in the commit): push no link children — 0 links.
#[test]
fn a_linked_markdown_publishes_its_links() {
    let mut ui = build();
    let styles = pass::default_styles(&ui);
    let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
    pass::layout(&mut ui, &styles, &mut st, Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 20000.0 });
    let table = <Ui as Widget>::SUB_TABLE;
    let id = |i: usize| (i + 1) as u64;
    let mut out: Vec<(NodeId, AkNode)> = Vec::new();
    emit_root(table, &ui, &st, &id, &mut out);
    let by_id: BTreeMap<u64, AkNode> = out.into_iter().map(|(i, n)| (i.0, n)).collect();
    let i = fulgurite::style::index_of_wid(table, "LinkedMarkdown").expect("#LinkedMarkdown");
    let para = &by_id[&(i as u64 + 1)];
    let kids: Vec<u64> = para.children().iter().map(|c| c.0).collect();
    let links: Vec<&AkNode> = kids.iter().filter_map(|k| by_id.get(k)).filter(|n| n.role() == Role::Link).collect();
    let plain = fulgurite::style::index_of_wid(table, "Markdown").expect("#Markdown");
    let plain_links = by_id[&(plain as u64 + 1)].children().len();
    println!(
        "LinkedMarkdown: {} Link child(ren) (bound 1), label {:?} (bound \"docs\"), ids {kids:?} (bound [{}]); plain Markdown children {plain_links} (bound 0)",
        links.len(),
        links.first().and_then(|n| n.label()),
        fulgurite::observe::instance_id(i as u64 + 1, 0, 0)
    );
    assert_eq!(links.len(), 1, "the link was not published as a Link child");
    let l = links[0];
    assert_eq!(l.label(), Some("docs"));
    assert_eq!(kids, [fulgurite::observe::instance_id(i as u64 + 1, 0, 0)], "the link's id is not instance_id(id, 0, 0)");
    assert!(l.supports_action(fulgurite::observe::accesskit::Action::Click), "a link offers no Click");
    let (b, pb) = (l.bounds().expect("bounds"), para.bounds().expect("paragraph bounds"));
    println!("link bounds {b:?} inside the paragraph's {pb:?}");
    assert!(b.x1 > b.x0 && b.x0 >= pb.x0 && b.x1 <= pb.x1 && b.y0 >= pb.y0 && b.y1 <= pb.y1, "the link's bounds are not inside its paragraph");
    assert_eq!(plain_links, 0, "a plain Markdown published link children");
}

#[derive(fulgurite::StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Illustrated {
    #[widget_id("doc")]
    doc: fulgurite_widgets::Markdown,
}

/// **A `Markdown` image is an `Image` child** — M87/T87.4: its alt text the
/// label, its placed box the bounds, the instance id `instance_id(id, n,
/// 1)` (row `n`, template node 1, so it never collides with link `n`'s
/// `instance_id(id, n, 0)`). The paragraph's value leaves the image span
/// out, so the alt is said once; an unresolved image publishes no child,
/// because its alt is drawn as words and the value holds them. Injection
/// (recorded in the commit): no image children pushed — 0 images.
#[test]
fn a_markdown_publishes_its_images() {
    use fulgurite_widgets::ImageRef;
    let mut ui = Illustrated {
        doc: fulgurite_widgets::Markdown::new("A chart:\n\n![sales by month](chart)\n\n![missing picture](nowhere)"),
    };
    ui.doc.set_images(&[ImageRef {
        name: "chart",
        id: fulgurite::display::ImageId(3),
        size: fulgurite::Size { w: 120.0, h: 80.0 },
    }]);
    let styles = pass::default_styles(&ui);
    let mut st = vec![fulgurite::NodeState::default(); <Illustrated as Widget>::NODE_COUNT];
    pass::layout(&mut ui, &styles, &mut st, Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 2000.0 });
    let table = <Illustrated as Widget>::SUB_TABLE;
    let mut out: Vec<(NodeId, AkNode)> = Vec::new();
    emit_root(table, &ui, &st, &|i: usize| (i + 1) as u64, &mut out);
    let by_id: BTreeMap<u64, AkNode> = out.into_iter().map(|(i, n)| (i.0, n)).collect();
    let i = fulgurite::style::index_of_wid(table, "doc").expect("#doc");
    let para = &by_id[&(i as u64 + 1)];
    let kids: Vec<u64> = para.children().iter().map(|c| c.0).collect();
    let images: Vec<&AkNode> = kids.iter().filter_map(|k| by_id.get(k)).filter(|n| n.role() == Role::Image).collect();
    let value = para.value().unwrap_or("");
    println!(
        "Markdown: {} Image child(ren) (bound 1), label {:?} (bound \"sales by month\"), ids {kids:?} (bound [{}]); value {value:?}",
        images.len(),
        images.first().and_then(|n| n.label()),
        fulgurite::observe::instance_id(i as u64 + 1, 0, 1)
    );
    assert_eq!(images.len(), 1, "the resolved image was not published as one Image child");
    assert_eq!(images[0].label(), Some("sales by month"), "the image's label is not its alt text");
    assert_eq!(kids, [fulgurite::observe::instance_id(i as u64 + 1, 0, 1)], "the image's id is not instance_id(id, 0, 1)");
    let b = images[0].bounds().expect("bounds");
    let s = st[i];
    let r = ui.doc.image_rect(0).expect("image rect");
    println!("image bounds {b:?}, placed {:?}", [s.pos.x + r[0], s.pos.y + r[1], s.pos.x + r[2], s.pos.y + r[3]]);
    assert!(((b.x1 - b.x0) - 120.0).abs() < 0.01 && ((b.y1 - b.y0) - 80.0).abs() < 0.01, "the bounds are not the image's box");
    assert!(!value.contains("sales") && value.contains("missing picture"), "the value says the drawn image's alt, or drops the unresolved one's words: {value:?}");
}

/// **A clickable chip is a button a reader can press, and says whether it
/// is selected** — M91, R-l-14. Since M57/B2 a chip is focusable, runs
/// `on_click` on Enter, Space or a click, and carries a controlled
/// `selected`; it still published `Label` with a value and no action, so
/// a screen reader announced a filter as static text, offered nothing to
/// activate, and never said it was selected. The role table's `Chip` row
/// pinned `Label`; the catalogue's chip has no handler, so the action
/// check above had nothing of the chip's to dispatch.
///
/// Built with `on_click` (which flips `selected`) and `selected: true`:
/// the node must be a `Button` named by its text, publish `Click`, and
/// report `toggled`; then `Click` dispatched as `Action::Default` must
/// come back handled and run the handler.
#[test]
fn a_clickable_chip_is_a_button_with_its_selected_state() {
    use fulgurite::observe::accesskit::Action as Ak;
    fn flip(app: &mut catalogue::CatApp, _: &fulgurite::EventCtx) {
        app.ui.chip.selected = !app.ui.chip.selected;
    }
    let make = || {
        let mut ui = build();
        ui.chip.on_click = Some(flip);
        ui.chip.selected = true;
        ui
    };
    let nodes = snapshot(&mut make());
    let n = &nodes["Chip"];
    println!(
        "Chip (on_click, selected): role={:?} label={:?} value={:?} Click={} toggled={:?}",
        n.role(),
        n.label(),
        n.value(),
        n.supports_action(Ak::Click),
        n.toggled()
    );
    assert_eq!(n.role(), Role::Button, "a clickable chip is not published as a button");
    assert_eq!(n.label(), Some("tag"), "a chip's text is not its name");
    assert!(n.supports_action(Ak::Click), "a clickable chip publishes no Click");
    assert_eq!(n.toggled(), Some(Toggled::True), "a selected chip does not say it is selected");

    // The published Click is handled, and runs `on_click`.
    let table = <Ui as Widget>::SUB_TABLE;
    let i = fulgurite::style::index_of_wid(table, "Chip").unwrap();
    let mut app = catalogue::CatApp { ui: make() };
    let styles = pass::default_styles(&app.ui);
    let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
    pass::layout(&mut app.ui, &styles, &mut st, Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 20000.0 });
    let mut input = fulgurite::event::InputState::default();
    let ev = fulgurite::Event::Action { node: i as u32, action: fulgurite::Action::Default };
    let handled = pass::dispatch(&mut app, &styles, &mut st, &mut input, &ev);
    println!("Action::Default on the chip: handled {handled}, selected after {}", app.ui.chip.selected);
    assert!(handled && !app.ui.chip.selected, "the chip's Click was not handled by on_click");

    // Unselected, it still reports its state, as false.
    let mut ui = make();
    ui.chip.selected = false;
    let nodes = snapshot(&mut ui);
    assert_eq!(nodes["Chip"].toggled(), Some(Toggled::False), "an unselected clickable chip reports no state");
}

/// **A tree publishes its rows: which is selected, which branch is open,
/// and what can be done to the selection** — M96/T96.16 (R-j-widgets-3).
/// `Tree::observe` set the role, the row count and a comma-joined value
/// of the visible labels, so after Down a screen reader announced nothing
/// new and an expansion changed only a string. Each shown row is now a
/// `TreeItem` child (label, level, `selected`, and `expanded` on a
/// branch), the tree names the selected one as its active descendant,
/// and the selected branch's Expand or Collapse is an action on the tree.
#[test]
fn a_tree_publishes_its_selected_row_and_its_branches() {
    use fulgurite::event::Key;
    use fulgurite::observe::accesskit::Action as Ak;
    let mut ui = build();
    // Down twice: the first row, then the second (the review's showing).
    ui.tree.selected = None;
    assert!(ui.tree.key(Key::Down) && ui.tree.key(Key::Down), "setup: Down did not move the selection");
    assert_eq!(ui.tree.selected, Some(1), "setup: two Downs did not select the second row");
    let styles = pass::default_styles(&ui);
    let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
    pass::layout(&mut ui, &styles, &mut st, Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 20000.0 });
    let table = <Ui as Widget>::SUB_TABLE;
    let mut out: Vec<(NodeId, AkNode)> = Vec::new();
    emit_root(table, &ui, &st, &|i: usize| (i + 1) as u64, &mut out);
    let i = fulgurite::style::index_of_wid(table, "Tree").unwrap();
    let tree = &out.iter().find(|(id, _)| id.0 == i as u64 + 1).expect("the tree was not emitted").1;
    let items: Vec<&(NodeId, AkNode)> = tree.children().iter().filter_map(|c| out.iter().find(|(id, _)| id == c)).collect();
    for (id, n) in &items {
        println!("  child {:#x}: {:?} {:?} level {:?} selected {:?} expanded {:?}", id.0, n.role(), n.label(), n.level(), n.is_selected(), n.is_expanded());
    }
    println!(
        "tree: {} children, active descendant {:?}, Expand {} Collapse {}",
        items.len(),
        tree.active_descendant(),
        tree.supports_action(Ak::Expand),
        tree.supports_action(Ak::Collapse)
    );
    assert_eq!(items.len(), 2, "the tree publishes {} rows of its 2 shown", items.len());
    let (root_id, root) = items[0];
    let (leaf_id, leaf) = items[1];
    assert_eq!((root.role(), root.label(), root.level()), (Role::TreeItem, Some("root"), Some(1)), "the first row");
    assert_eq!((leaf.role(), leaf.label(), leaf.level()), (Role::TreeItem, Some("leaf"), Some(2)), "the second row");
    assert_eq!((root.is_selected(), leaf.is_selected()), (Some(false), Some(true)), "the selection is not published");
    assert_eq!((root.is_expanded(), leaf.is_expanded()), (Some(true), None), "the branch's state is not published");
    assert_eq!(tree.active_descendant(), Some(*leaf_id), "the tree does not name its selected row");
    assert!(!tree.supports_action(Ak::Expand) && !tree.supports_action(Ak::Collapse), "a selected leaf has nothing to fold");
    // **The press's twins** (M97/T97.7, R-k-close-11): on the last shown
    // row a step back and a click, and no step on; dispatched below.
    println!(
        "tree on its last row: Increment {} Decrement {} Click {}",
        tree.supports_action(Ak::Increment),
        tree.supports_action(Ak::Decrement),
        tree.supports_action(Ak::Click)
    );
    assert!(
        !tree.supports_action(Ak::Increment) && tree.supports_action(Ak::Decrement) && tree.supports_action(Ak::Click),
        "the last shown row's steps: Increment must be absent, Decrement and Click present"
    );
    let _ = root_id;
    {
        let mut app = catalogue::CatApp { ui: build() };
        app.ui.tree.selected = Some(1);
        let styles = pass::default_styles(&app.ui);
        let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
        pass::layout(&mut app.ui, &styles, &mut st, Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 20000.0 });
        let mut input = fulgurite::event::InputState::default();
        let mut send = |app: &mut catalogue::CatApp, a| {
            pass::dispatch(app, &styles, &mut st, &mut input, &fulgurite::Event::Action { node: i as u32, action: a })
        };
        let up = send(&mut app, fulgurite::Action::Decrement);
        let at_top = app.ui.tree.selected;
        let refused = !send(&mut app, fulgurite::Action::Decrement);
        let click = send(&mut app, fulgurite::Action::Default);
        let chosen = app.ui.tree.take_chosen();
        println!("Decrement from row 1: handled {up}, selected {at_top:?}; again refused {refused}; Default handled {click}, chosen {chosen:?}");
        assert!(up && at_top == Some(0), "Decrement did not step the selection back a row");
        assert!(refused, "Decrement on the first row was handled");
        assert!(click && chosen == Some(0), "a click did not choose the selected row");
    }

    // The selected branch: Collapse, and dispatched it folds the leaf away.
    let mut app = catalogue::CatApp { ui: build() };
    app.ui.tree.selected = Some(0);
    let styles = pass::default_styles(&app.ui);
    let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
    pass::layout(&mut app.ui, &styles, &mut st, Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 20000.0 });
    let mut out: Vec<(NodeId, AkNode)> = Vec::new();
    emit_root(table, &app.ui, &st, &|i: usize| (i + 1) as u64, &mut out);
    let tree = &out.iter().find(|(id, _)| id.0 == i as u64 + 1).unwrap().1;
    assert!(tree.supports_action(Ak::Collapse) && !tree.supports_action(Ak::Expand), "an open selected branch publishes no Collapse");
    let mut input = fulgurite::event::InputState::default();
    let ev = fulgurite::Event::Action { node: i as u32, action: fulgurite::Action::Collapse };
    let handled = pass::dispatch(&mut app, &styles, &mut st, &mut input, &ev);
    println!("Collapse on the selected branch: handled {handled}, open after {}", app.ui.tree.is_open(0));
    assert!(handled && !app.ui.tree.is_open(0), "Collapse on the selected branch did not fold it");
}

/// **A reader opens and closes a menu bar's menu through the pass** —
/// M97/T97.7 (R-k-close-11): Expand on the bar opens the roving title's
/// menu, the open bar then publishes Collapse and not Expand, and Collapse
/// reaches the bar past its own open popup and closes it. Prints the
/// published actions at each step.
#[test]
fn a_menu_bar_opens_and_closes_by_a_readers_actions() {
    use fulgurite::observe::accesskit::Action as Ak;
    let table = <Ui as Widget>::SUB_TABLE;
    let i = fulgurite::style::index_of_wid(table, "MenuBar").unwrap();
    let mut app = catalogue::CatApp { ui: build() };
    let styles = pass::default_styles(&app.ui);
    let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
    let lim = Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 20000.0 };
    let mut input = fulgurite::event::InputState::default();
    let bar = |app: &catalogue::CatApp, st: &[fulgurite::NodeState]| {
        let mut out: Vec<(NodeId, AkNode)> = Vec::new();
        emit_root(table, &app.ui, st, &|i: usize| (i + 1) as u64, &mut out);
        out.into_iter().find(|(id, _)| id.0 == i as u64 + 1).expect("the bar was not emitted").1
    };
    pass::layout(&mut app.ui, &styles, &mut st, lim);
    let before = bar(&app, &st);
    let opened = pass::dispatch(&mut app, &styles, &mut st, &mut input, &fulgurite::Event::Action { node: i as u32, action: fulgurite::Action::Expand });
    pass::layout(&mut app.ui, &styles, &mut st, lim);
    let open = bar(&app, &st);
    println!(
        "closed: Expand {} Collapse {}; Expand handled {opened}, open {:?}; open: Expand {} Collapse {}",
        before.supports_action(Ak::Expand),
        before.supports_action(Ak::Collapse),
        app.ui.menubar.open_title(),
        open.supports_action(Ak::Expand),
        open.supports_action(Ak::Collapse)
    );
    assert!(before.supports_action(Ak::Expand) && !before.supports_action(Ak::Collapse), "a closed bar: Expand, not Collapse");
    assert!(opened && app.ui.menubar.open_title().is_some(), "Expand did not open the roving title's menu");
    assert!(open.supports_action(Ak::Collapse) && !open.supports_action(Ak::Expand), "an open bar: Collapse, not Expand");
    let closed = pass::dispatch(&mut app, &styles, &mut st, &mut input, &fulgurite::Event::Action { node: i as u32, action: fulgurite::Action::Collapse });
    pass::layout(&mut app.ui, &styles, &mut st, lim);
    println!("Collapse handled {closed}, open {:?}", app.ui.menubar.open_title());
    assert!(closed && app.ui.menubar.open_title().is_none(), "Collapse did not close the menu");
}
