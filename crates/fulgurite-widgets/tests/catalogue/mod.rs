//! **Every widget in this crate, in one tree** — M54/T54.0.
//!
//! Shared by the role table (`a11y_roles.rs`) and the contrast harness
//! (`text_contrast.rs`), so both read the same catalogue: one field per
//! `Node` impl (the toggles in both states, each strip with a selected
//! and an unselected item), each seeded by [`build`] so it has something
//! to say and something to paint.
#![allow(dead_code, clippy::field_reassign_with_default)]

pub mod keys;

use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::{
    Avatar, Combobox, Drawer, LinkedMarkdown, Markdown, Menu, Modal, Pad, PickList, Picker, Sheet, Strip,
    BOTTOM, COLOR, DATE, FILE, RAIL, TABS, TIME,
};

/// The application the catalogue's handlers run on — M54/T54.4: the
/// role table dispatches actions, and a handler needs a state to run on.
#[derive(fulgurite::App, Default)]
pub struct CatApp {
    #[tree]
    pub ui: Ui,
}

pub type S = CatApp;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
pub struct Ui {
    #[widget_id("Label")]
    pub label: Label<String>,
    #[widget_id("Button")]
    pub button: Button<S, String>,
    #[widget_id("Fixed")]
    pub fixed: Fixed,
    #[widget_id("Spacer")]
    pub spacer: Spacer,
    #[widget_id("CheckBox-off")]
    pub cb_off: CheckBox<S>,
    #[widget_id("CheckBox-on")]
    pub cb_on: CheckBox<S>,
    #[widget_id("Switch-off")]
    pub sw_off: Switch<S>,
    #[widget_id("Switch-on")]
    pub sw_on: Switch<S>,
    #[widget_id("Radio-off")]
    pub ra_off: Radio<S>,
    #[widget_id("Radio-on")]
    pub ra_on: Radio<S>,
    #[widget_id("Slider")]
    pub slider: Slider,
    #[widget_id("TextInput")]
    pub input: TextInput<String>,
    #[widget_id("TextArea")]
    pub area: TextArea<String>,
    #[widget_id("Image")]
    pub image: Image,
    // M84/T84.8: a video, and its seek track (`#video-track`) as a part.
    #[widget_id("Video")]
    pub video: Video<S>,
    #[widget_id("ScrollView")]
    pub scroll: ScrollView<Label<String>>,
    #[widget_id("Select")]
    pub select: Select<S, ()>,
    #[widget_id("Popup")]
    pub popup: Popup<Label<String>>,
    #[widget_id("Glass")]
    pub glass: Glass<Label<String>>,
    #[widget_id("NumberInput")]
    pub number: NumberInput,
    #[widget_id("RangeSlider")]
    pub range: RangeSlider,
    #[widget_id("SearchField")]
    pub search: SearchField,
    #[widget_id("OptionList")]
    pub options: OptionList<2>,
    #[widget_id("PickList")]
    pub picklist: PickList<2>,
    #[widget_id("Combobox")]
    pub combobox: Combobox<2>,
    #[widget_id("Menu")]
    pub menu: Menu<2>,
    // M90/T90.4: a context menu around a label (closed), and a command
    // list on its own, so its rows are drawn and read.
    #[widget_id("ContextMenu")]
    pub context: ContextMenu<Label<String>>,
    #[widget_id("CommandList")]
    pub commands: CommandList,
    // M90/T90.5: a menu bar of two sections, closed.
    #[widget_id("MenuBar")]
    pub menubar: MenuBar,
    #[widget_id("ProgressBar")]
    pub progress: ProgressBar,
    #[widget_id("Spinner")]
    pub spinner: Spinner,
    #[widget_id("Skeleton")]
    pub skeleton: Skeleton,
    #[widget_id("BarChart")]
    pub bar: BarChart<2>,
    #[widget_id("LineChart")]
    pub line: LineChart<2>,
    #[widget_id("PieChart")]
    pub pie: PieChart<2>,
    #[widget_id("Pad")]
    pub pad: Pad<COLOR, 0>,
    #[widget_id("ColorPicker")]
    pub color: Picker<COLOR, 0>,
    #[widget_id("DatePicker")]
    pub date: Picker<DATE, 0>,
    #[widget_id("TimePicker")]
    pub time: Picker<TIME, 0>,
    #[widget_id("FilePicker")]
    pub file: Picker<FILE, 2>,
    #[widget_id("SplitPane")]
    pub split: SplitPane<Label<String>, Label<String>>,
    #[widget_id("Collapsible")]
    pub collapsible: Collapsible<Label<String>, String>,
    #[widget_id("PaneGrid")]
    pub panes: PaneGrid<Label<String>, Label<String>, Label<String>, Label<String>>,
    #[widget_id("Tabs")]
    pub tabs: Strip<TABS, 2>,
    #[widget_id("BottomNav")]
    pub bottom: Strip<BOTTOM, 2>,
    #[widget_id("NavigationRail")]
    pub rail: Strip<RAIL, 2>,
    #[widget_id("AppBar")]
    pub appbar: AppBar<String>,
    #[widget_id("PullToRefresh")]
    pub pull: PullToRefresh<Label<String>>,
    #[widget_id("Card")]
    pub card: Card<Label<String>>,
    // M85/T85.2: a label pinned at an offset.
    #[widget_id("Pin")]
    pub pin: Pin<Label<String>>,
    // M85/T85.4: a label told when it enters the view. In the tree, not
    // an arena, so the arena refusal does not apply.
    #[widget_id("Pop")]
    pub pop: Pop<S, Label<String>>,
    #[widget_id("Toast")]
    pub toast: Toast<String>,
    #[widget_id("Tooltip")]
    pub tooltip: Tooltip<Label<String>, String>,
    #[widget_id("Modal")]
    pub modal: Modal<Label<String>>,
    #[widget_id("Sheet")]
    pub sheet: Sheet<Label<String>>,
    #[widget_id("Drawer")]
    pub drawer: Drawer<Label<String>>,
    #[widget_id("Pagination")]
    pub pagination: Pagination,
    #[widget_id("Tree")]
    pub tree: Tree<2>,
    #[widget_id("DataGrid")]
    pub grid: DataGrid<Label<String>, (), 2>,
    #[widget_id("RichText")]
    pub rich: RichText,
    #[widget_id("Markdown")]
    pub markdown: Markdown,
    #[widget_id("LinkedMarkdown")]
    pub linked: LinkedMarkdown<S>,
    #[widget_id("RichTextEditor")]
    pub editor: RichTextEditor,
    #[widget_id("PaintBox")]
    pub paint: PaintBox,
    #[widget_id("Divider")]
    pub divider: Divider,
    #[widget_id("Badge")]
    pub badge: Badge<String>,
    // Its handlers take the application (M57/B2 made a chip pressable).
    #[widget_id("Chip")]
    pub chip: Chip<String, CatApp>,
    // A control with its words beside it (M57/B11); the row reads as its
    // label.
    #[widget_id("Labelled")]
    pub labelled: fulgurite_widgets::Labelled<fulgurite_widgets::ops::Fixed>,
    #[widget_id("Avatar")]
    pub avatar: Avatar<String>,
    #[widget_id("Icon")]
    pub icon: Icon,
    // M80/T80.4: read-only text that takes focus and a selection; built
    // with its text selected, so the contrast harness measures the run
    // over its tint.
    #[widget_id("Selectable")]
    pub selectable: Selectable<String>,
    // M82/T82.8: a run drawn as outlines at an angle; under the catalogue's
    // stand-in measurer it paints its axis-aligned fallback, which the
    // contrast harness reads as text.
    #[widget_id("VectorText")]
    pub vector: VectorText<String>,
    // M83/T83.6: a node a custom shader draws, only in a build with this
    // crate's `shader`. A headless frame has no shader table, so it paints
    // its fallback: a solid fill from its first four uniform bytes.
    #[cfg(feature = "shader")]
    #[widget_id("ShaderView")]
    pub shader: fulgurite_widgets::ShaderView<16>,
}

/// What the catalogue's context menu and command list offer.
const COMMANDS: [fulgurite::menu::MenuEntry; 3] = [
    fulgurite::menu::MenuEntry::new("Cut", 1),
    fulgurite::menu::MenuEntry::new("Copy", 2),
    fulgurite::menu::MenuEntry::new("Paste", 3),
];

/// The catalogue's menu bar.
const BAR: [fulgurite::menu::MenuSection; 2] = [
    fulgurite::menu::MenuSection { title: "File", entries: &COMMANDS },
    fulgurite::menu::MenuSection { title: "Edit", entries: &COMMANDS },
];

/// `{prefix}{i}` written into `buf`, not the heap: **a bind is
/// steady-state code** (M29/T29.5), and these ran `format!` on every
/// layout of their repeaters, so every frame that re-laid the catalogue
/// allocated three times for the fixture alone, which is what
/// `step_allocs.rs` found when it first counted a step here (M98/T98.28).
fn numbered<'b>(buf: &'b mut [u8; 32], prefix: &str, i: usize) -> &'b str {
    use core::fmt::Write;
    struct W<'b>(&'b mut [u8; 32], usize);
    impl Write for W<'_> {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let end = self.1 + s.len();
            self.0.get_mut(self.1..end).ok_or(core::fmt::Error)?.copy_from_slice(s.as_bytes());
            self.1 = end;
            Ok(())
        }
    }
    let mut w = W(buf, 0);
    write!(w, "{prefix}{i}").expect("a numbered label fits 32 bytes");
    let n = w.1;
    core::str::from_utf8(&buf[..n]).expect("written from `str`s")
}

fn bind_row(l: &mut Label<String>, i: usize, _: &()) {
    l.set_str(numbered(&mut [0; 32], "row ", i));
}

fn bind_select(r: &mut fulgurite_widgets::select::Row<S>, i: usize, _: &()) {
    r.label.clear();
    r.label.push_str(numbered(&mut [0; 32], "option ", i));
}

/// Every row's widget, seeded so it has something to say.
pub fn build() -> Ui {
    build_named(fulgurite::widget::SpokenName::new)
}

/// [`build`], with every spoken name made by `name` — M104/T104.15
/// (GitHub #19): `a11y_roles.rs` names the catalogue with strings built at
/// run time, which is the whole family of `set_label` and `set_alt`.
pub fn build_named(name: fn(&'static str) -> fulgurite::widget::SpokenName) -> Ui {
    let mut ui = Ui::default();
    ui.label = Label::new("a label".into());
    ui.button.label = "Save".into();
    // Wired, so each publishes the `Click` it then handles (M92/T92.99):
    // a control with no handler announces none.
    ui.button.on_click = Some(|_, _| {});
    for t in [&mut ui.cb_off, &mut ui.cb_on] {
        t.on_toggle = Some(|_, _| {});
    }
    for t in [&mut ui.sw_off, &mut ui.sw_on] {
        t.on_toggle = Some(|_, _| {});
    }
    for t in [&mut ui.ra_off, &mut ui.ra_on] {
        t.on_toggle = Some(|_, _| {});
    }
    ui.cb_on.on = true;
    ui.sw_on.on = true;
    ui.ra_on.on = true;
    // Every control that can carry a name is built with one (M54/T54.3):
    // the role table requires it to reach the emitted node.
    for (t, l) in [(&mut ui.cb_off, "Subscribe"), (&mut ui.cb_on, "Agree")] {
        t.set_label(name(l));
    }
    for (t, l) in [(&mut ui.sw_off, "Wi-Fi"), (&mut ui.sw_on, "Bluetooth")] {
        t.set_label(name(l));
    }
    for (t, l) in [(&mut ui.ra_off, "Small"), (&mut ui.ra_on, "Large")] {
        t.set_label(name(l));
    }
    ui.slider = Slider::new(0.25);
    ui.slider.set_label(name("Volume"));
    ui.input = TextInput::new("typed");
    ui.input.set_label(name("Name"));
    ui.area = TextArea::new("two\nlines");
    ui.area.set_label(name("Notes"));
    ui.image = Image::new(fulgurite::ImageId(1), fulgurite::Size { w: 16.0, h: 16.0 });
    ui.image.set_alt(name("A red square"));
    ui.video = Video::new(fulgurite::ImageId(1), fulgurite::Size { w: 16.0, h: 16.0 });
    ui.video.duration_ms = 65_000;
    ui.video.position_ms = 5_000;
    ui.video.set_label(name("A clip"));
    ui.scroll.content = Label::new("scrolled".into());
    ui.select = Select::new(3, 20.0, bind_select);
    ui.select.trigger.label = "option 0".into();
    ui.select.set_label(name("Size"));
    ui.number = NumberInput::new(3.0, 0.0, 10.0, 1.0);
    ui.number.set_label(name("Quantity"));
    ui.range = RangeSlider::new(0.2, 0.8);
    ui.range.set_label(name("Price"));
    // Off the middle, so a reader's `SetValue(0.5)` moves them, and named
    // (M95/T95.11, R-i-widgets-5).
    ui.split.set_split(0.4);
    ui.split.set_label(name("Sidebar"));
    ui.panes.set_divider(0, 0.4);
    ui.panes.set_label(name("Workspace"));
    ui.search = SearchField::new("query");
    ui.search.set_label(name("Search"));
    ui.options = OptionList::new(["one", "two"]);
    ui.picklist = PickList::new(["one", "two"]);
    ui.combobox = Combobox::new(["one", "two"]);
    ui.menu = Menu::new(["one", "two"]);
    ui.picklist.set_label(name("Fruit"));
    ui.combobox.set_label(name("City"));
    ui.menu.set_label(name("Actions"));
    ui.context = ContextMenu::new(Label::new("right-click me".into()), &COMMANDS);
    ui.commands = CommandList::new(&COMMANDS);
    ui.menubar = MenuBar::new(&BAR);
    ui.color.set_label(name("Colour"));
    ui.date.set_label(name("Date"));
    ui.time.set_label(name("Time"));
    ui.file.set_label(name("File"));
    ui.progress = ProgressBar::new(0.4);
    ui.bar = BarChart::new(&[1.0, 2.0]);
    ui.line = LineChart::new(&[1.0, 2.0]);
    ui.pie = PieChart::new(&[1.0, 2.0]);
    ui.collapsible = Collapsible::new("Details".into(), Label::new("body".into()));
    ui.tabs = Strip::new(["One", "Two"]);
    ui.bottom = Strip::new(["One", "Two"]);
    ui.rail = Strip::new(["One", "Two"]);
    ui.appbar = AppBar::new("Title".into());
    ui.card = Card::new(Label::new("in a card".into()));
    ui.pin = Pin::new(Label::new("pinned".into()), 8.0, 4.0);
    ui.pop = Pop::new(Label::new("popped".into()));
    // Closable, so the × (a focusable part since M97/T97.7) is in every
    // sweep: its focus, its announcement, its click action.
    ui.toast = Toast::new("Saved".into());
    ui.toast.closable = true;
    ui.tooltip = Tooltip::new(Label::new("anchor".into()), "a tip".into());
    ui.pagination = Pagination::new(5);
    ui.tree = Tree::new([Branch::new("root", 0), Branch::new("leaf", 1)]);
    ui.grid = DataGrid::new(["Name", "Size"], 3, 20.0, bind_row);
    ui.rich = RichText::new("some rich text");
    ui.markdown = Markdown::new("some **bold** text");
    ui.linked = LinkedMarkdown::linked("see [docs](https://a.example) now");
    ui.editor = RichTextEditor::new("edit me");
    ui.editor.set_label(name("Body"));
    ui.badge = Badge::new("3".into());
    ui.chip = Chip::new("tag".into());
    ui.labelled = fulgurite_widgets::Labelled::new(fulgurite_widgets::ops::Fixed { w: 16.0, h: 16.0 }, "Remember me");
    ui.avatar.set("AB".into());
    // M98/T98.19 (Q8): every role a reader needs a name for carries one.
    ui.options.set_label(name("Numbers"));
    ui.pad.set_label(name("Swatches"));
    ui.context.set_label(name("Edit"));
    ui.commands.set_label(name("Commands"));
    ui.menubar.set_label(name("Application"));
    ui.tabs.set_label(name("Sections"));
    ui.bottom.set_label(name("Destinations"));
    ui.rail.set_label(name("Places"));
    ui.modal.set_label(name("Confirm"));
    ui.sheet.set_label(name("Details"));
    ui.drawer.set_label(name("Navigation"));
    ui.pagination.set_label(name("Pages"));
    ui.tree.set_label(name("Files"));
    ui.grid.set_label(name("Sizes"));
    ui.selectable = Selectable::new("selectable text".into());
    ui.selectable.select_all();
    ui.vector = VectorText::new("turned".into(), 30.0);
    #[cfg(feature = "shader")]
    {
        ui.shader = fulgurite_widgets::ShaderView::default().sized(16.0, 16.0);
        ui.shader.set_uniforms(&[0x25, 0x63, 0xeb, 0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        ui.shader.set_label(name("A blue plasma"));
    }
    ui
}


/// The catalogue's frame: defaults for styles, laid out in `width`, and
/// painted with its overlays, as a window would.
pub fn frame(ui: &mut Ui, width: f32) -> (Vec<fulgurite::Style>, Vec<fulgurite::NodeState>, fulgurite::DisplayList) {
    use fulgurite::widget::Widget;
    let styles = fulgurite::pass::default_styles(ui);
    let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
    fulgurite::pass::layout(
        ui,
        &styles,
        &mut st,
        fulgurite::Constraints { min_w: 0.0, max_w: width, min_h: 0.0, max_h: 20000.0 },
    );
    let mut list = fulgurite::DisplayList::new();
    let mut ov = fulgurite::overlay::Overlays::<8>::default();
    fulgurite::pass::paint_overlaid(&*ui, &st, &mut list, &mut ov);
    (styles, st, list)
}
