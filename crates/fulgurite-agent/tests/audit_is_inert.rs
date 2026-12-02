//! Observing a frame must not change it.
//!
//! `audit.rs`'s module doc names, as a scar adopted from Lumen's own
//! review rather than re-earned, that "Lumen's `lint()` was re-shaping
//! every text node per call". The intrinsic probe then measured every
//! leaf twice per frame *through `layout`*, which writes `Label`'s
//! measurement memo — so the memo ended each frame keyed on the probe's
//! constraints and missed on the next one. Measured before the fix: 0
//! text measurements per idle frame with no agent, 400 of 400 with the
//! agent attached. `docs/plan-review-fixes.md` F2.1.

use fulgurite::cx::TextMeasure;
use fulgurite_widgets::ops::{Fixed, Label};
use fulgurite::widget::Node;
use fulgurite::{pass, Constraints, LayoutCx, NodeState, Size, StaticTree, Widget};
use fulgurite_agent::{Agent, TreeMut};

/// The framework's kinds, read from its source — the table
/// `fulgurite-widgets/tests/style_reads.rs` is held to (M94/T94.17).
#[path = "../../fulgurite-widgets/tests/support/kinds.rs"]
mod source_kinds;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("a")]
    a: Label,
    #[widget_id("b")]
    b: Label,
    mark: Fixed,
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 400.0 };

/// Counts every call that reaches the text stack.
#[derive(Default)]
struct Counting {
    calls: std::cell::Cell<usize>,
}

impl TextMeasure for Counting {
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
        self.calls.set(self.calls.get() + 1);
        fulgurite::BlockMetrics.measure(text, size, max_w)
    }
}

struct Fixture {
    ui: Ui,
    st: [NodeState; Ui::NODE_COUNT],
    styles: Vec<fulgurite::Style>,
    agent: Agent,
    metrics: Counting,
}

impl Fixture {
    fn new() -> Self {
        let mut ui = Ui::default();
        ui.a.set("first label");
        ui.b.set("second label");
        ui.mark = Fixed { w: 10.0, h: 10.0 };
        let styles = pass::default_styles(&ui);
        Fixture {
            ui,
            st: [NodeState::default(); Ui::NODE_COUNT],
            styles,
            agent: Agent::new(),
            metrics: Counting::default(),
        }
    }

    /// One frame's layout, reporting how many measurements it needed.
    fn layout(&mut self) -> usize {
        let before = self.metrics.calls.get();
        let mut cx = LayoutCx::new(&mut self.metrics);
        self.ui.layout(&mut cx, VIEW, &self.styles, &mut self.st, 0);
        self.metrics.calls.get() - before
    }

    fn observe(&mut self) {
        let mut tree = TreeMut::of_root(&mut self.ui, &self.styles, &self.st);
        self.agent.frame_done(&mut tree, fulgurite_agent::FrameTiming::passes(1, 1));
    }
}

#[test]
fn observing_a_frame_does_not_force_a_re_measure_on_the_next_one() {
    let mut f = Fixture::new();
    assert_eq!(f.layout(), 2, "first frame measures both labels");
    assert_eq!(f.layout(), 0, "an idle frame measures nothing — the memo holds");

    f.observe();
    assert_eq!(
        f.layout(),
        0,
        "and it still measures nothing after the agent has looked at it"
    );

    // Repeatedly, since the failure was per-frame and unbounded.
    for _ in 0..10 {
        f.observe();
        assert_eq!(f.layout(), 0, "every subsequent frame too");
    }
}

#[test]
fn the_memo_stays_warm_across_frame_done() {
    let mut f = Fixture::new();
    f.layout();
    assert!(f.ui.a.measure_is_warm(VIEW, &f.styles[1], 1.0, 0), "warm before");
    f.observe();
    assert!(f.ui.a.measure_is_warm(VIEW, &f.styles[1], 1.0, 0), "and warm after — the probe left no trace");
}

#[test]
fn a_real_change_still_re_measures_exactly_one_label() {
    let mut f = Fixture::new();
    f.layout();
    f.observe();
    f.ui.b.set("a different second label");
    assert_eq!(f.layout(), 1, "only the label that changed");
}

// ---------------------------------------------------------------------
// M41/T41.0 (`docs/plan-boundaries-repair.md` §1.2, R1-F5): the audit's
// probe under the `Boundaries` default, in the window's order.
//
// `Node::probe`'s provided body is `self.layout(..)`, and `TextInput`
// and `TextArea` did not override it until M41/T41.4. Their `layout` writes the scroll
// offset from the limits it is handed, and the audit probes every leaf
// at 1e6 and 2e6 px — so after `frame_done` a scrolled field holds a
// scroll of zero. Under `Everything` the next frame's layout puts it
// back and nothing shows. Under `Boundaries` an unrelated hover marks
// only the hovered node, the field is skipped, and paint draws the
// probe's scroll.
//
// Built without `shadow-oracle` (rule 2): the oracle's second layout
// would repair the field before paint and hide the defect.
// ---------------------------------------------------------------------

mod bounded {
    use fulgurite::invalidate::{Everything, Invalidation};
    use fulgurite::prelude::*;
    use fulgurite::retain::Incremental;
    use fulgurite::style::{Length, Patch, Rule, Selector};
    use fulgurite::{Cmd, DisplayList, Event};
    use fulgurite_agent::{Agent, FrameTiming, TreeMut};
    use fulgurite_shell::Host;
    use fulgurite_widgets::prelude::*;

    /// The fields in a container of their own. A derived container
    /// skips at the top of its own `layout`, and a leaf is laid out
    /// whenever its parent is — so fields beside the hovered button, in
    /// one column, would be laid out again by the hover's mark and the
    /// case could not fail.
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 4.0)]
    struct Fields {
        #[widget_id("field")]
        field: TextInput,
        #[widget_id("area")]
        area: TextArea,
    }

    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 4.0)]
    struct Buttons {
        #[widget_id("hover")]
        hover: Button<Form>,
        #[widget_id("other")]
        other: Button<Form>,
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 4.0)]
    struct Ui {
        fields: Fields,
        buttons: Buttons,
    }

    #[derive(DeriveApp, Default)]
    struct Form {
        #[tree]
        ui: Ui,
    }

    /// `BlockMetrics`' advance and wrap, **with clusters**: a text area
    /// places its caret — and so its scroll — from the clusters, and the
    /// stand-in reports none, so under it no area ever scrolls and the
    /// area's half of this case could not fail.
    struct Blocks;

    impl fulgurite::TextMeasure for Blocks {
        fn measure(&mut self, text: &str, size: f32, max_w: f32) -> fulgurite::Size {
            fulgurite::BlockMetrics.measure(text, size, max_w)
        }

        fn shape(
            &mut self,
            text: &str,
            size: f32,
            weight: f32,
            max_w: f32,
            sink: &mut dyn fulgurite::cx::GlyphSink,
        ) -> fulgurite::Size {
            let adv = size * 0.5;
            let per_line = if max_w.is_finite() && max_w > 0.0 { (max_w / adv).floor().max(1.0) as usize } else { usize::MAX };
            for b in 0..=text.len() {
                let (line, col) = (b / per_line, b % per_line);
                sink.cluster(fulgurite::cx::Cluster { byte: b as u32, x: col as f32 * adv, line: fulgurite::cx::line_ix(line), rtl: false });
            }
            self.measure_weighted(text, size, weight, max_w)
        }
    }

    /// A measurer unlike `Blocks`: a wider advance, so anything a probe
    /// measures differs from what the frame's layout measured.
    struct Wide;

    impl fulgurite::TextMeasure for Wide {
        fn measure(&mut self, text: &str, size: f32, max_w: f32) -> fulgurite::Size {
            fulgurite::BlockMetrics.measure(text, size * 1.5, max_w)
        }
    }

    const LINE: &str = "a line of text long enough to scroll the field sideways";
    const PARAGRAPH: &str = "a paragraph long enough to wrap onto several lines in a two hundred pixel window";

    /// The x of the field's run, and the y and text of the area's first
    /// painted line.
    ///
    /// **A line, not the value** (M45/T45.11): a text area paints one run
    /// per visible line, so its scroll shows as which line comes first and
    /// where. A probe that pinned the scroll to zero paints the
    /// paragraph's first line at the padding edge.
    fn text_at(list: &DisplayList, field: &str, area: &str) -> (Option<f32>, Option<(f32, String)>) {
        let mut out = (None, None);
        for c in &list.cmds {
            if let Cmd::Text { rect, text, .. } = c {
                let s = list.str_of(*text);
                if s == field {
                    out.0 = Some(rect[0]);
                } else if out.1.is_none() && !s.is_empty() && area.contains(s) {
                    out.1 = Some((rect[1], s.to_owned()));
                }
            }
        }
        out
    }

    fn centre<I: Invalidation>(h: &Host<Form, Incremental, I>, wid: &str) -> (f32, f32) {
        let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap();
        let s = h.states[i];
        (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
    }

    fn typed<I: Invalidation>(h: &mut Host<Form, Incremental, I>, wid: &str, text: &str) {
        let (x, y) = centre(h, wid);
        h.click(x, y);
        h.pump_with(&mut Blocks);
        for ch in text.chars() {
            // A newline is Enter, as a window delivers it.
            h.post(match ch {
                '\n' => Event::Key { key: fulgurite::Key::Enter, down: true },
                ch => Event::Text { ch },
            });
            h.pump_with(&mut Blocks);
        }
    }

    /// A session with a scrolled field and a scrolled area, focus parked
    /// on neither, so the next frames change nothing about them.
    fn session<I: Invalidation>() -> Host<Form, Incremental, I> {
        let mut h: Host<Form, Incremental, I> = Host::new(Form::default(), 200, 240);
        // A fixed height and a paragraph that wraps at the window's
        // width: the probe's 1e6 px width unwraps it to one line, and the
        // scroll clamp — computed from the wrapped height — then pins the
        // scroll to zero.
        h.set_stylesheet(&[Rule::new(
            Selector::Id("area"),
            Patch::new().width(Length::FILL).height(Length::Fixed(40.0)),
        )]);
        h.pump_with(&mut Blocks);
        typed(&mut h, "field", LINE);
        typed(&mut h, "area", PARAGRAPH);
        h.pump_with(&mut Blocks);
        h
    }

    /// Three arms, one session: `Everything` with the agent,
    /// `Boundaries<256>` with the agent, and `Boundaries<256>` without.
    #[test]
    fn the_audit_leaves_no_trace_under_boundaries() {
        let mut e: Host<Form, Incremental, Everything> = session();
        let mut b: Host<Form> = session();
        let mut plain: Host<Form> = session();
        let (mut ae, mut ab) = (Agent::new(), Agent::new());
        let (field, area) = (e.app.ui.fields.field.as_str().to_owned(), e.app.ui.fields.area.as_str().to_owned());
        let hover = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "hover").unwrap();
        let other = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "other").unwrap();
        let fs = e.states[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "field").unwrap()];
        let edge = fs.pos.x + fs.pad.0;
        let as_ = e.states[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "area").unwrap()];
        let top = as_.pos.y + as_.pad.1;
        let (ex, ey) = text_at(&e.list, &field, &area);
        println!("settled: Everything field x {ex:?} (pad edge {edge}), area y {ey:?} (pad edge {top})");
        assert!(ex.is_some_and(|x| x < edge), "Everything's field did not scroll, so this case cannot fail");
        assert!(
            ey.as_ref().is_some_and(|(y, s)| *y < top || !area.starts_with(s.as_str())),
            "Everything's area did not scroll, so its half cannot fail"
        );
        let mut differing = 0;
        for f in 0..3 {
            // The window's order: frame, then the agent, then the next
            // input, then the next frame.
            {
                let mut t = TreeMut::of_root(e.app.tree_mut(), &e.styles, &e.states);
                ae.frame_done(&mut t, FrameTiming::passes(1, 1));
            }
            {
                let mut t = TreeMut::of_root(b.app.tree_mut(), &b.styles, &b.states);
                ab.frame_done(&mut t, FrameTiming::passes(1, 1));
            }
            // An unrelated hover, alternating so each frame moves it.
            let (x, y) = centre(&e, if f % 2 == 0 { "hover" } else { "other" });
            let target = if f % 2 == 0 { hover } else { other };
            for h in [&mut e as &mut dyn Pumped, &mut b, &mut plain] {
                h.hover(x, y);
            }
            assert!(e.states[target].hovered && b.states[target].hovered, "setup: frame {f}'s hover did not land");
            let (xe, ye) = text_at(&e.list, &field, &area);
            let (xb, yb) = text_at(&b.list, &field, &area);
            let (xp, yp) = text_at(&plain.list, &field, &area);
            let (e_, b_, p_) = ((xe, ye.clone()), (xb, yb.clone()), (xp, yp.clone()));
            println!(
                "frame {f}: field x — Everything+agent {xe:?}, Boundaries+agent {xb:?}, Boundaries alone {xp:?} | \
                 area first line — {ye:?}, {yb:?}, {yp:?} | bound: all equal -> {}",
                e_ == b_ && e_ == p_
            );
            if e_ != b_ || e_ != p_ {
                differing += 1;
            }
        }
        assert_eq!(differing, 0, "{differing} of 3 frames painted the audit's probe instead of the fields' scroll");
    }

    /// Object-safe pumping for the three arms.
    trait Pumped {
        fn hover(&mut self, x: f32, y: f32);
    }

    impl<I: Invalidation> Pumped for Host<Form, Incremental, I> {
        fn hover(&mut self, x: f32, y: f32) {
            self.post(Event::PointerMove { x, y });
            let handled = self.pump_with(&mut Blocks);
            assert!(!handled, "setup: a hover must be unhandled, or it marks everything");
        }
    }

    // -----------------------------------------------------------------
    // M41/T41.4: the sweep. The named case covers two widgets; this is
    // what catches the *next* widget whose `layout` writes state that
    // paint reads, since `Node::probe`'s provided body is `layout`.
    // -----------------------------------------------------------------

    /// A leaf of most kinds the widget crate ships, each holding state
    /// a probe could disturb where it has any.
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 2.0)]
    struct Kinds {
        label: Label<String>,
        button: Button<Sweep>,
        #[widget_id("field")]
        field: TextInput,
        #[widget_id("area")]
        area: TextArea,
        slider: Slider,
        check: CheckBox<Sweep>,
        switch: Switch<Sweep>,
        radio: Radio<Sweep>,
        badge: Badge,
        chip: Chip<&'static str, Sweep>,
        progress: ProgressBar,
        divider: Divider,
        spinner: Spinner,
        skeleton: Skeleton,
        avatar: Avatar,
        #[widget_id("number")]
        number: NumberInput,
        range: RangeSlider,
        search: SearchField,
        rich: RichText,
        markdown: Markdown,
        editor: RichTextEditor,
        // M41/T41.7: the leaves the first sweep left out. Its claim was
        // "every leaf kind the widget crate ships", and the live oracle
        // then found `Pagination` — not in this list — painting the
        // probe's measurements in the showcase.
        pages: Pagination,
        tree: Tree<2>,
        tabs: Tabs<3>,
        bottom: BottomNav<2>,
        rail: NavigationRail<2>,
        // M91 (R-widgets-other-1): in a box shorter than its rows and
        // scrolled, as a `Popup` holds a long chooser's list. An empty
        // list, which this sweep had, has no scroll to reset.
        #[widget_id("cap")]
        cap: Capped,
        colours: ColorPicker,
        days: DatePicker,
        picklist: PickList<4>,
        appbar: AppBar<String>,
        paint: PaintBox,
        bars: BarChart<4>,
        // M94/T94.17: every kind the first two lists left out, read from
        // the source (`the_sweep_holds_every_kind_the_framework_ships`).
        // Leaves the audit probes ...
        fixed: Fixed,
        image: Image,
        lines: LineChart<4>,
        pie: PieChart<4>,
        selectable: Selectable<String>,
        vector: VectorText<String>,
        toast: Toast<String>,
        commands: fulgurite_widgets::CommandList,
        row: fulgurite_widgets::select::Row<Sweep>,
        times: TimePicker,
        files: FilePicker<2>,
        // ... and kinds with children, whose leaves it probes in their
        // place. The overlays are shut, as an audit finds them between
        // uses: a shut one's content is absent, which the audit skips.
        card: Card<Label<String>>,
        collapsible: Collapsible<Label<String>, String>,
        combobox: Combobox<4>,
        menu: Menu<4>,
        context: fulgurite_widgets::ContextMenu<Label<String>>,
        menubar: fulgurite_widgets::MenuBar,
        grid: DataGrid<Label<String>, (), 2>,
        modal: Modal<Label<String>>,
        sheet: Sheet<Label<String>>,
        drawer: Drawer<Label<String>>,
        split: SplitPane<Label<String>, Label<String>>,
        vsplit: fulgurite_widgets::VSplitPane<Label<String>, Label<String>>,
        panes: PaneGrid<Label<String>, Label<String>, Label<String>, Label<String>>,
        pull: PullToRefresh<Label<String>>,
        pin: Pin<Label<String>>,
        pop: Pop<Sweep, Label<String>>,
        tooltip: Tooltip<Label<String>, String>,
        labelled: Labelled<CheckBox<Sweep>>,
        scroll: ScrollView<Label<String>>,
        glass: Glass<Label<String>>,
        select: Select<Sweep, ()>,
        either: fulgurite::Either<Label<String>, Fixed>,
        list: fulgurite::List<Label<String>>,
        island: fulgurite::Dyn<Sweep>,
        repeat: fulgurite::repeat::Repeat<Label<String>, ()>,
        video: fulgurite_widgets::Video<Sweep>,
    }

    /// What the sweep's command list, context menu and menu bar offer.
    const COMMANDS: [fulgurite::menu::MenuEntry; 2] =
        [fulgurite::menu::MenuEntry::new("Cut", 1), fulgurite::menu::MenuEntry::new("Copy", 2)];
    const BAR: [fulgurite::menu::MenuSection; 1] =
        [fulgurite::menu::MenuSection { title: "File", entries: &COMMANDS }];

    fn bind_label(l: &mut Label<String>, row: usize, _: &()) {
        l.set(format!("row {row}"));
    }

    fn bind_row(r: &mut fulgurite_widgets::select::Row<Sweep>, row: usize, _: &()) {
        r.label = format!("option {row}");
    }

    fn label(text: &str) -> Label<String> {
        let mut l = Label::<String>::default();
        l.set(text.to_owned());
        l
    }

    /// **Kinds the sweep cannot hold, each with its reason** — M94/T94.17.
    const NOT_SWEPT: &[(&str, &str)] = &[
        (
            "vacant",
            "private to `fulgurite::hatch`: an empty `Dyn`'s placeholder row, which no application \
             can place in a table",
        ),
        (
            "shaderview",
            "behind `fulgurite-widgets/shader`, which this crate's tests do not turn on; \
             `style_reads.rs` measures it when it is on",
        ),
    ];

    /// **The sweep's tree holds every kind the framework ships** —
    /// M94/T94.17. Its claim was "every leaf kind the widget crate ships",
    /// written from memory, and the critic of the review at `282f4ac4`
    /// found it short. A kind is held as a leaf the sweep probes (the
    /// audit probes exactly the leaves: `child_count == 0` and not a
    /// container) or as a node with children, whose leaves are probed in
    /// its place, as the audit does.
    #[test]
    fn the_sweep_holds_every_kind_the_framework_ships() {
        let source = super::source_kinds::framework_kinds();
        let (table, seeds) = (<Kinds as Widget>::SUB_TABLE, <Kinds as Widget>::SEEDS);
        let mut leaves = std::collections::BTreeSet::new();
        let mut parents = std::collections::BTreeSet::new();
        for (d, s) in table.iter().zip(seeds) {
            if d.child_count == 0 && !d.is_container() {
                leaves.insert(s.kind);
            } else {
                parents.insert(s.kind);
            }
        }
        let exempt: Vec<&str> = NOT_SWEPT.iter().map(|(k, _)| *k).collect();
        let held = |k: &str| leaves.contains(k) || parents.contains(k);
        let missing: Vec<String> = source
            .iter()
            .filter(|(k, _)| !held(k) && !exempt.contains(&k.as_str()))
            .map(|(k, sites)| format!("{k} ({})", sites.join(", ")))
            .collect();
        let stale: Vec<&str> = exempt.iter().copied().filter(|k| !source.contains_key(*k) || held(k)).collect();
        let swept = source.keys().filter(|k| leaves.contains(k.as_str())).count();
        let above = source.keys().filter(|k| !leaves.contains(k.as_str()) && parents.contains(k.as_str())).count();
        println!(
            "{} framework kinds: {swept} swept as leaves, {above} held only as parents of swept leaves, \
             {} exempt, {} missing (bound 0)",
            source.len(),
            exempt.len(),
            missing.len()
        );
        assert!(source.len() > 60, "setup: only {} kinds read from the source", source.len());
        assert!(stale.is_empty(), "an exemption names a kind the source lacks or the sweep holds: {stale:?}");
        assert!(missing.is_empty(), "{} kind(s) the sweep's tree does not hold:\n{}", missing.len(), missing.join("\n"));
    }

    /// **Kinds the extended sweep found not inert, until each is fixed** —
    /// M94/T94.17. Each is taken off by the commit that fixes it, which is
    /// that commit's red; a kind on the list that is inert fails the test.
    const INERT_PENDING: &[&str] = &["list", "dyn"];

    /// A column shorter than its list, so the list's height comes from
    /// its limits — the case a probe's 1e6 px box changes.
    #[derive(StaticTree, Default)]
    #[widget(column)]
    struct Capped {
        #[widget_id("options")]
        options: OptionList<8>,
    }

    #[derive(DeriveApp, Default)]
    struct Sweep {
        #[tree]
        ui: Kinds,
    }

    /// For every live leaf: paint it, probe it at the audit's two limits
    /// into scratch state, paint it again from the frame's state, and
    /// compare. A probe that writes anything paint reads moves the hash.
    ///
    /// **The probe measures with a different measurer than the layout
    /// did** (M41/T41.7). That is the window's case: it lays out with
    /// `FontMetrics`, and the agent's audit probes with the block
    /// stand-in unless the host installs its own. Probing with the same
    /// measurer hid every widget that caches a measured width, because
    /// the probe wrote back the value that was already there.
    #[test]
    fn a_probe_changes_nothing_any_leaf_paints() {
        let mut app = Sweep::default();
        // Content, so a widget that measures its items has something to
        // measure: a strip with no items and a pagination of one page
        // cannot show a probe writing their measured widths.
        app.ui.pages = Pagination::new(30);
        app.ui.tree = Tree::new([Branch::new("root", 0), Branch::new("leaf", 1)]);
        app.ui.tabs = Tabs::new(["One", "Two", "Three"]);
        app.ui.bottom = BottomNav::new(["Home", "Search"]);
        app.ui.rail = NavigationRail::new(["Mail", "Chat"]);
        app.ui.rich = RichText::new(PARAGRAPH);
        app.ui.markdown = Markdown::new(PARAGRAPH);
        app.ui.cap.options = OptionList::new(["one", "two", "three", "four", "five", "six", "seven", "eight"]);
        // M94/T94.17: the kinds added to hold every kind, each with
        // something to measure.
        app.ui.fixed = Fixed { w: 20.0, h: 10.0 };
        app.ui.image = Image::new(fulgurite::ImageId(1), fulgurite::Size { w: 40.0, h: 30.0 });
        app.ui.lines = LineChart::new(&[1.0, 3.0, 2.0]);
        app.ui.pie = PieChart::new(&[1.0, 3.0, 2.0]);
        app.ui.selectable = Selectable::new(PARAGRAPH.to_owned());
        app.ui.vector = VectorText::new("turned".to_owned(), 30.0);
        app.ui.toast = Toast::new("Saved".to_owned());
        app.ui.commands = fulgurite_widgets::CommandList::new(&COMMANDS);
        app.ui.row.label = "option".to_owned();
        app.ui.files = FilePicker::new().with_files(["a.txt", "b.txt"]);
        app.ui.card = Card::new(label("in a card"));
        app.ui.collapsible = Collapsible::new("Details".to_owned(), label("body"));
        app.ui.combobox = Combobox::new(["one", "two"]);
        app.ui.menu = Menu::new(["one", "two"]);
        app.ui.context = fulgurite_widgets::ContextMenu::new(label("right-click me"), &COMMANDS);
        app.ui.menubar = fulgurite_widgets::MenuBar::new(&BAR);
        app.ui.grid = DataGrid::new(["Name", "Size"], 3, 20.0, bind_label);
        app.ui.split = SplitPane::new(label("left"), label("right"));
        app.ui.vsplit = fulgurite_widgets::VSplitPane::new(label("top"), label("bottom"));
        app.ui.panes = PaneGrid::new(label("a"), label("b"), label("c"), label("d"));
        app.ui.pull = PullToRefresh::new(label("pull me"));
        app.ui.pin = Pin::new(label("pinned"), 8.0, 4.0);
        app.ui.pop = Pop::new(label("popped"));
        app.ui.tooltip = Tooltip::new(label("anchor"), "a tip".to_owned());
        app.ui.labelled = Labelled::new(CheckBox::default(), "remember");
        app.ui.scroll.content = label("scrolled");
        app.ui.glass.content = label("glass");
        app.ui.select = Select::new(3, 20.0, bind_row);
        app.ui.either = fulgurite::Either::new(label("a"), Fixed { w: 4.0, h: 4.0 });
        app.ui.list = fulgurite::List::new(vec![label("one"), label("two")]);
        app.ui.island = fulgurite::Dyn::new(label("dyn"));
        app.ui.repeat = fulgurite::repeat::Repeat::new(3, 20.0, bind_label);
        app.ui.video = fulgurite_widgets::Video::new(fulgurite::ImageId(1), fulgurite::Size { w: 40.0, h: 30.0 });
        app.ui.video.duration_ms = 65_000;
        app.ui.video.position_ms = 5_000;
        let mut h: Host<Sweep, Incremental, Everything> = Host::new(app, 200, 4000);
        h.set_stylesheet(&[
            Rule::new(Selector::Id("area"), Patch::new().width(Length::FILL).height(Length::Fixed(40.0))),
            Rule::new(Selector::Id("cap"), Patch::new().height(Length::Fixed(60.0))),
        ]);
        h.pump_with(&mut Blocks);
        // The two widgets whose probe the named case covers, scrolled —
        // a field at rest has no scroll for a probe to reset.
        let centre = |h: &Host<Sweep, Incremental, Everything>, wid: &str| {
            let i = fulgurite::style::index_of_wid(<Kinds as Widget>::SUB_TABLE, wid).unwrap();
            let s = h.states[i];
            (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
        };
        // The number field last, so it stays focused: a focused field is
        // what the showcase's drive leaves behind, and its caret is drawn
        // from what `layout` shaped (M41/T41.7).
        for (wid, text) in [("field", LINE), ("area", PARAGRAPH), ("number", "12345678901234567890")] {
            let (x, y) = centre(&h, wid);
            h.click(x, y);
            h.pump_with(&mut Blocks);
            for ch in text.chars() {
                h.post(Event::Text { ch });
                h.pump_with(&mut Blocks);
            }
        }
        h.pump_with(&mut Blocks);
        // The list scrolled: a wheel over it, asserted to have landed.
        let (x, y) = centre(&h, "options");
        h.post(Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy: -40.0 });
        let scrolled = h.pump_with(&mut Blocks);
        let o = h.states[fulgurite::style::index_of_wid(<Kinds as Widget>::SUB_TABLE, "options").unwrap()];
        println!("option list box {:?}, wheel handled {scrolled}", o.size);
        assert!(scrolled && o.size.h <= 60.0, "setup: the option list did not scroll inside its 60 px box");

        const A: fulgurite::Constraints = fulgurite::Constraints { min_w: 0.0, max_w: 1.0e6, min_h: 0.0, max_h: 1.0e6 };
        const B: fulgurite::Constraints = fulgurite::Constraints { min_w: 0.0, max_w: 2.0e6, min_h: 0.0, max_h: 2.0e6 };
        let table = <Kinds as Widget>::SUB_TABLE;
        let (mut swept, mut moved) = (0, Vec::new());
        for (i, d) in table.iter().enumerate() {
            if d.child_count != 0 {
                continue;
            }
            let paint = |h: &Host<Sweep, Incremental, Everything>| {
                let mut l = DisplayList::new();
                h.app.tree().node(i).paint(&h.states, i, &mut l);
                l.hash_from(0)
            };
            let before = paint(&h);
            let mut scratch = h.states.clone();
            let styles = h.styles.clone();
            let mut m = Wide;
            let mut cx = fulgurite::LayoutCx::new(&mut m);
            let node = h.app.tree_mut().node_mut(i);
            node.probe(&mut cx, A, &styles, &mut scratch, i);
            node.probe(&mut cx, B, &styles, &mut scratch, i);
            swept += 1;
            if paint(&h) != before {
                moved.push((i, h.app.tree().node(i).kind_name()));
            }
        }
        let (pending, moved): (Vec<_>, Vec<_>) = moved.into_iter().partition(|(_, k)| INERT_PENDING.contains(k));
        println!("swept {swept} leaves; paint moved under a probe: {moved:?} (bound: none); pending {pending:?}");
        assert!(swept >= 20, "setup: only {swept} leaves swept");
        assert!(moved.is_empty(), "a probe changed what these leaves paint: {moved:?}");
        let stale: Vec<&&str> = INERT_PENDING.iter().filter(|k| !pending.iter().any(|(_, p)| p == *k)).collect();
        assert!(stale.is_empty(), "a pending kind is inert now; take it off `INERT_PENDING`: {stale:?}");
    }
}
