//! The stage: every demo in the tree at once, all but one hidden.
//!
//! # Why not `Dyn`
//!
//! The first version of this file put one `Dyn` island on the stage and
//! swapped its content per selection. It looked right and **every
//! interactive widget in it was dead**: `Dyn` was a `Box<dyn Node>`, and
//! its `Handlers<S>` impl returned `None` unconditionally, because the
//! application type is exactly what type erasure erased. A button inside
//! an island could be hit-tested, hovered and pressed, and no handler
//! would ever run. (`Dyn` was given a `NodeFor<S>` supertrait in M23 and
//! does route handlers now; the stage still does not use one, for the
//! reason below.)
//!
//! # Why an enum
//!
//! A typed variant can be *read*, so a `Slider`'s value reaches the
//! readout. Through a `Dyn` it could not, and the catalogue had a flag
//! apologising for it.
//!
//! # What M24 removed from this file
//!
//! Eighteen `Option` fields and the `fill_all` / `clear` / `shown`
//! trio — 111 lines whose content was the number eighteen, and a
//! `clear` with one field left out was the one bug that shape made
//! possible.
//!
//! The `Option` stack existed because the enum switch **did not work**:
//! the cascade read a node's kind and defaults off the *live tree*, and
//! an inactive variant has no live node, so every hidden demo resolved
//! the container's defaults and painted as a bare text run. The test
//! that catches it says so in as many words: *"Badge drew only text on
//! the stage — it looks like a label"*.
//!
//! `Option` could paper over that by being briefly all-`Some` when the
//! stylesheet was set; an enum holds one variant by definition and has
//! no such moment, which is why the workaround could not be carried
//! across. M24/T24.1 moved both facts to the type (`Widget::SEEDS`), and
//! the enum this file always wanted became writable.
//! `docs/plan-select.md`.
//!
//! The price is the tree carries all eighteen demos. That is the trade a
//! static tree offers — space for reach — and at this size it is
//! nothing.

use super::*;

/// One labelled control: the box and its text, kept together.
///
/// **A nested row, not padding.** The grouping gap has to be wider
/// between pairs than inside one, and neither lever on a flat row can do
/// it: padding on the *label* is subtracted from the box its text is
/// measured against (it wrapped "Blue"), and padding on a *fixed-size*
/// control is ignored outright — `resolve_self` returns the `Fixed`
/// width whatever the padding says. So the pair is its own row with its
/// own spacing, and the outer row spaces the pairs.
/// A toggle and its words, as one control — M57/B11.
///
/// These were a macro-stamped row per instance: a `Toggle` beside a
/// `Label`, seven types so each control had its own address (M27/T27.3's
/// `W1011`). Clicking the words did nothing, because the label was a
/// separate node with no handler. [`Labelled`] makes the words part of
/// the control's target, and since the author id now sits on the demo's
/// own fields, one generic type per shape is enough; the control is
/// `#d_checkbox_a > #labelled-control`.
pub type PairCheck = Labelled<CheckBox<Store>>;
pub type PairSwitch = Labelled<Switch<Store>>;
pub type PairRadio = Labelled<Radio<Store>>;

/// A card with something on it — the point being that the something is
/// live. `docs/plan-widgets-gallery.md` §3 records what a wrapper that
/// does not route handlers looks like: every control inside it is
/// hit-testable, hoverable, pressable and wired to nothing.
/// M27/T27.8's fifth, which the tranche's table named and its as-built
/// section did not: four panes and three dividers.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DPaneGrid {
    #[widget_id("d_panegrid_a")]
    pub a: PaneGrid<Label<String>, Label<String>, Label<String>, Label<String>>,
}

/// M27/T27.12's four: the text tail and the draw callback.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DRichText {
    #[widget_id("d_richtext_a")]
    pub a: RichText,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DMarkdown {
    #[widget_id("d_markdown_a")]
    pub a: Markdown,
}

/// M87/T87.3: links that run the application's handler.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DMdLinks {
    #[widget_id("d_mdlinks_a")]
    pub a: LinkedMarkdown<Store>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DRichTextEditor {
    #[widget_id("d_editor_a")]
    pub a: RichTextEditor,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DPaintBox {
    #[widget_id("d_paintbox_a")]
    pub a: PaintBox,
}

/// M82/T82.8: one run at 0°, 30° and 90°, drawn as outlines.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 24.0)]
pub struct DVectorText {
    #[widget_id("d_vectortext_a")]
    pub a: VectorText,
    #[widget_id("d_vectortext_b")]
    pub b: VectorText,
    #[widget_id("d_vectortext_c")]
    pub c: VectorText,
}

/// M83/T83.6: a box a custom shader draws -- only with the showcase's
/// `shader` feature. The default software backend shows its fallback.
#[cfg(feature = "shader")]
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DShaderView {
    #[widget_id("d_shaderview_a")]
    pub a: fulgurite_widgets::ShaderView<16>,
}

/// M84/T84.3: an animated image -- the committed GIF `catalog::SPIN`,
/// decoded at boot into the program's `ImageStore`, its `frame` written by
/// `advance` from the store's `Playback` -- and a button that pauses it.
/// The image is an `Image` whose `frame` moves; there is no second widget
/// type for an animated one.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 16.0)]
pub struct DImage {
    #[widget_id("d_image")]
    pub a: Image,
    #[widget_id("d_image_pause")]
    pub pause: Button<Store>,
}

/// M84/T84.8: a video -- the same committed GIF, played as a stream by a
/// `GifFeed` subscription into the application's own store (`App::images`),
/// with the widget's play/pause, seek track and time. Every field the widget
/// shows is the store's, written back by `refresh`.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DVideo {
    #[widget_id("d_video")]
    pub a: Video<Store>,
}

/// M27/T27.11's four. Each is a trigger and a popup of cells, and the
/// only thing that differs is what a cell says — which is why they are
/// one type with a `KIND` and four demos rather than four widgets.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DColorPicker {
    #[widget_id("d_colorpicker_a")]
    pub a: ColorPicker,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DDatePicker {
    #[widget_id("d_datepicker_a")]
    pub a: DatePicker,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DTimePicker {
    #[widget_id("d_timepicker_a")]
    pub a: TimePicker,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DFilePicker {
    #[widget_id("d_filepicker_a")]
    /// Its names are `String`s, as names read from a directory are
    /// (M92/T92.92): the one demo whose options are data.
    pub a: FilePicker<8, String>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DPagination {
    #[widget_id("d_pagination_a")]
    pub a: Pagination,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DTree {
    #[widget_id("d_tree_a")]
    pub a: Tree<7>,
}

/// A grid's rows are the **application's**, bound by the `fn` `Repeat`
/// takes — which is why this demo declares a row type and the chooser
/// demos do not.
/// One cell of a grid row.
///
/// **A container, not a bare `Label`.** A derived container is `FILL`
/// across its main axis, so a row of these divides its width evenly —
/// which is exactly the column the grid's header is drawn over. A bare
/// `Label` is `Shrink`, so cell 1 starts wherever cell 0's text ended
/// and the values sat 72 px left of their heading (M27/T27.11, finding
/// 4). Declared in the type rather than in the stylesheet because a
/// rule naming a *repeated row's* node matches nothing while its demo
/// is off stage, and an ambient `W1010` for a rule that is right is the
/// false positive the audit exists to avoid.
///
/// **It pads its own text** off the column's rule by the grid's
/// `CELL_INSET`: the rules sit on the column boundaries the grid hands
/// its rows, and only the row's own cell can inset a label inside it.
#[derive(StaticTree)]
#[widget(row, spacing = 0.0)]
pub struct GridCell {
    pub lead: Fixed,
    #[widget_id("d_grid_cell")]
    pub l: Label<String>,
}

impl Default for GridCell {
    fn default() -> Self {
        GridCell { lead: Fixed { w: DataGrid::<GridRow, (), 4>::CELL_INSET, h: 0.0 }, l: Label::default() }
    }
}

/// A cell whose text sits at its end, for numbers (M57/B51): a filling
/// spacer, then the label, then the inset. In the type for the reason
/// `GridCell` gives — an `align` rule on the repeated row's node matched
/// nothing while the grid was off stage, and the live drive's `W1010`
/// said so.
#[derive(StaticTree)]
#[widget(row, spacing = 0.0)]
pub struct EndCell {
    pub fill: Spacer,
    #[widget_id("d_grid_cell_end")]
    pub l: Label<String>,
    pub trail: Fixed,
}

impl Default for EndCell {
    fn default() -> Self {
        EndCell { fill: Spacer, l: Label::default(), trail: Fixed { w: DataGrid::<GridRow, (), 4>::CELL_INSET, h: 0.0 } }
    }
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
pub struct GridRow {
    #[widget_id("d_grid_name")]
    pub name: GridCell,
    #[widget_id("d_grid_kind")]
    pub kind: GridCell,
    #[widget_id("d_grid_size")]
    pub size: EndCell,
    #[widget_id("d_grid_lines")]
    pub lines: EndCell,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DDataGrid {
    #[widget_id("d_datagrid_a")]
    pub a: DataGrid<GridRow, (), 4>,
}

/// Twelve buttons in a `ScrollView` too short for them — M44/T44.10.
/// The first carries an id, so a drive can put focus inside the view.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
pub struct ScrollRows {
    #[widget_id("d_scroll_first")]
    pub r0: Button<Store, String>,
    pub r1: Button<Store, String>,
    pub r2: Button<Store, String>,
    pub r3: Button<Store, String>,
    pub r4: Button<Store, String>,
    pub r5: Button<Store, String>,
    pub r6: Button<Store, String>,
    pub r7: Button<Store, String>,
    pub r8: Button<Store, String>,
    pub r9: Button<Store, String>,
    pub r10: Button<Store, String>,
    pub r11: Button<Store, String>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DScrollView {
    #[widget_id("d_scrollview_a")]
    pub a: ScrollView<ScrollRows>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DPickList {
    #[widget_id("d_picklist_a")]
    pub a: PickList<6>,
}

/// `Select`, controlled (M33/T33.3): the application owns whether it is
/// open and which option is chosen. It was the showcase's own picker
/// until M56 moved navigation into a sidebar, and it is a demo now so the
/// dropdown is still on screen and still driven.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DSelect {
    #[widget_id("d_select_a")]
    pub a: fulgurite_widgets::select::Select<crate::Store, ()>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DCombobox {
    #[widget_id("d_combobox_a")]
    pub a: Combobox<6>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DMenu {
    /// Opens the menu again (M57/C3): a menu with no way back in could be
    /// used once and then the demo was empty.
    #[widget_id("d_menu_open")]
    pub open: Button<Store, String>,
    #[widget_id("d_menu_a")]
    pub a: Menu<4>,
}

/// M90/T90.4: a button with a context menu. Its menu is data
/// (`catalog::CONTEXT`); a choice reaches the application through
/// `Program::on_menu`, which the readout reports.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DContextMenu {
    #[widget_id("d_context_a")]
    pub a: ContextMenu<Button<Store, String>>,
}

/// M90/T90.5: the drawn menu bar, from the same sections the program
/// declares with `Program::menu` (`catalog::MENU_BAR`); a choice and an
/// accelerator both reach `Program::on_menu`, which the readout reports.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DMenuBar {
    #[widget_id("d_menubar_a")]
    pub a: MenuBar,
}

/// A wrap: six chips that reflow when the box narrows.
#[derive(StaticTree, Default)]
#[widget(wrap, spacing = 8.0)]
pub struct DWrap {
    #[widget_id("d_wrap_a")]
    pub a: Chip<String, Store>,
    #[widget_id("d_wrap_b")]
    pub b: Chip<String, Store>,
    #[widget_id("d_wrap_c")]
    pub c: Chip<String, Store>,
    #[widget_id("d_wrap_d")]
    pub d: Chip<String, Store>,
    #[widget_id("d_wrap_e")]
    pub e: Chip<String, Store>,
    #[widget_id("d_wrap_f")]
    pub f: Chip<String, Store>,
}

/// A grid: the same six, in three columns however wide the box.
#[derive(StaticTree, Default)]
#[widget(grid, columns = 3, spacing = 8.0)]
pub struct DGrid {
    #[widget_id("d_grid_a")]
    pub a: Badge<String>,
    #[widget_id("d_grid_b")]
    pub b: Badge<String>,
    #[widget_id("d_grid_c")]
    pub c: Badge<String>,
    #[widget_id("d_grid_d")]
    pub d: Badge<String>,
    #[widget_id("d_grid_e")]
    pub e: Badge<String>,
    #[widget_id("d_grid_f")]
    pub f: Badge<String>,
}

/// `Length::Flexible` — M85/T85.1. A row of two bars: the first is
/// `flexible(1)` with 80 px of content, the second `fill`. Each has half
/// the row as its share, so the first stays at its 80 px and the fill
/// takes everything it left (`docs/layout-and-storage-decisions.md` §2).
#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
pub struct DLayout {
    #[widget_id("d_layout_flex")]
    pub flex: Fixed,
    #[widget_id("d_layout_fill")]
    pub fill: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DSplitPane {
    #[widget_id("d_split_a")]
    pub a: SplitPane<Label<String>, Label<String>>,
}

/// An accordion is a **column of `Collapsible`s**, not a widget: a
/// container's children are its fields here, so the one-open rule is
/// three lines in the application rather than a type per section count.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
pub struct DAccordion {
    #[widget_id("d_acc_a")]
    pub a: Collapsible<Label<String>, String>,
    #[widget_id("d_acc_b")]
    pub b: Collapsible<Label<String>, String>,
    #[widget_id("d_acc_c")]
    pub c: Collapsible<Label<String>, String>,
}

/// The three veils. Each is seeded **open**, because a closed one is
/// absent by construction — `layout` zeroes it — and a demo of a modal
/// that shows nothing is a demo of nothing.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DModal {
    #[widget_id("d_modal_a")]
    pub a: Modal<ModalBody>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DSheet {
    #[widget_id("d_sheet_a")]
    pub a: Sheet<SheetBody>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DDrawer {
    #[widget_id("d_drawer_a")]
    pub a: Drawer<DrawerBody>,
}

/// What sits on a veil: a title and a control, so the demo shows that a
/// wrapper routes handlers as well as that it paints.
///
/// **One type per instance**, stamped from a macro, for the reason
/// `pair!` above gives: a `#[widget_id]` lives on a *type's* field, so a
/// composite used three times carries each id three times and `W1011`
/// reports all of them as unaddressable. `just widget-drive` found this
/// the moment it tried to press a veil's scrim — `#d_veil_title` matched
/// three nodes and `ui.resolve` refused. That is the **third** time this
/// shape has appeared in M27; the first was `PairCheck`.
macro_rules! veil_body {
    ($name:ident, $tid:literal, $gid:literal) => {
        #[derive(StaticTree, Default)]
        #[widget(column, spacing = 10.0)]
        #[widget_class("veil-body")]
        pub struct $name {
            #[widget_id($tid)]
            #[widget_class("veil-title")]
            pub title: Label<String>,
            #[widget_id($gid)]
            #[widget_class("veil-go")]
            pub go: Button<Store, String>,
        }
    };
}

veil_body!(ModalBody, "d_modal_title", "d_modal_go");
veil_body!(SheetBody, "d_sheet_title", "d_sheet_go");
veil_body!(DrawerBody, "d_drawer_title", "d_drawer_go");

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
pub struct DTabs {
    #[widget_id("d_tabs_a")]
    pub a: Tabs<4>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
pub struct DBottomNav {
    #[widget_id("d_bottomnav_a")]
    pub a: BottomNav<4>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DNavigationRail {
    #[widget_id("d_rail_a")]
    pub a: NavigationRail<4>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
pub struct DAppBar {
    #[widget_id("d_appbar_a")]
    /// With both slots (M57/B39): a leading Back and a Save action.
    pub a: AppBar<String, Button<Store, String>, Button<Store, String>>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
pub struct DPullToRefresh {
    #[widget_id("d_pull_a")]
    pub a: PullToRefresh<Label<String>>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DNumberInput {
    #[widget_id("d_number_a")]
    pub a: NumberInput,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
pub struct DRangeSlider {
    #[widget_id("d_range_a")]
    pub a: RangeSlider,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DSearchField {
    #[widget_id("d_search_a")]
    pub a: SearchField,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DCard {
    #[widget_id("d_card_a")]
    pub a: Card<CardBody>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
pub struct CardBody {
    #[widget_id("d_card_title")]
    pub title: Label<String>,
    #[widget_id("d_card_go")]
    pub go: Button<Store, String>,
}

/// `Pin` — M85/T85.2. A button pinned at (112, 64) inside a 240 x 120
/// raised box: the pin fills the box, and the offset moves the button
/// only within it.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DPin {
    #[widget_id("d_pin_a")]
    pub a: Pin<PinBody>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
pub struct PinBody {
    #[widget_id("d_pin_go")]
    pub go: Button<Store, String>,
}

/// `Pop` — M85/T85.4. Four rows and a placeholder just below them in a
/// `ScrollView` too short for all of it: the placeholder is a `Pop`, and
/// scrolling it into the viewport tells the application, which "loads"
/// it (the placeholder's text, written by `refresh`). Just below the
/// fold, so one PageDown brings it in.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
pub struct PopRows {
    #[widget_id("d_pop_first")]
    pub r0: Button<Store, String>,
    pub r1: Button<Store, String>,
    pub r2: Button<Store, String>,
    pub r3: Button<Store, String>,
    #[widget_id("d_pop_item")]
    pub item: Pop<Store, PopImage>,
}

/// The Pop demo's placeholder, image-sized: a raised box whose text says
/// whether it has loaded. A container of its own, so the sheet can reach
/// the label inside the pop by id.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct PopImage {
    #[widget_id("d_pop_img")]
    pub text: Label<String>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct DPop {
    #[widget_id("d_pop_a")]
    pub a: ScrollView<PopRows>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DToast {
    /// Shows the floating toast (M57/B34).
    #[widget_id("d_toast_show")]
    pub show: Button<Store, String>,
    /// A toast that floats at the window's bottom centre, closable, and
    /// gone after a few seconds — the kind an application raises.
    pub a: Popup<ToastSlot>,
    /// The long message, in the flow, for its width.
    #[widget_id("d_toast_b")]
    pub b: Toast<String>,
}

/// The floating toast, under an author id: a `Popup` has no part id for
/// its content, so the id rides on this one-field struct.
#[derive(StaticTree, Default)]
#[widget(column)]
pub struct ToastSlot {
    #[widget_id("d_toast_a")]
    pub t: Toast<String>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DTooltip {
    #[widget_id("d_tooltip_a")]
    pub a: Tooltip<Button<Store, String>, String>,
}

/// A paragraph, and two switches that restyle it — M80/T80.2 and T80.3.
/// Each writes the store, and the program's `style_by` turns that into a
/// `line_height(1.5)` or `overflow(Ellipsis)` rule on the label, so the
/// demo shows a style field changing a measured box, not a widget field.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
pub struct DLabel {
    #[widget_id("d_label_spacing")]
    pub spacing: PairSwitch,
    /// M80/T80.3: one line, cut with `…`, in the demo's fixed 320 px.
    #[widget_id("d_label_ellipsis")]
    pub ellipsis: PairSwitch,
    #[widget_id("d_label_a")]
    pub a: Label<String>,
}

/// A paragraph a reader can select and copy — M80/T80.4. It opens with
/// its whole text selected, so the tint is on the stage (and in the
/// contrast gates) before anyone drags.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
pub struct DSelectable {
    #[widget_id("d_selectable_a")]
    pub a: Selectable<String>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DBadge {
    #[widget_id("d_badge_a")]
    pub a: Badge<String>,
    #[widget_id("d_badge_b")]
    pub b: Badge<String>,
    #[widget_id("d_badge_c")]
    pub c: Badge<String>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DChip {
    #[widget_id("d_chip_a")]
    pub a: Chip<String, Store>,
    #[widget_id("d_chip_b")]
    pub b: Chip<String, Store>,
    #[widget_id("d_chip_c")]
    pub c: Chip<String, Store>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DAvatar {
    #[widget_id("d_avatar_a")]
    pub a: Avatar<String>,
    #[widget_id("d_avatar_b")]
    pub b: Avatar<String>,
    #[widget_id("d_avatar_c")]
    pub c: Avatar<String>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DIcon {
    #[widget_id("d_icon_a")]
    pub a: Icon,
    #[widget_id("d_icon_b")]
    pub b: Icon,
    #[widget_id("d_icon_c")]
    pub c: Icon,
    #[widget_id("d_icon_d")]
    pub d: Icon,
    #[widget_id("d_icon_e")]
    pub e: Icon,
    #[widget_id("d_icon_f")]
    pub f: Icon,
    #[widget_id("d_icon_g")]
    pub g: Icon,
    #[widget_id("d_icon_h")]
    pub h: Icon,
    /// The ninth mark (M57/B4): the blurb said eight and the enum has nine.
    #[widget_id("d_icon_i")]
    pub i: Icon,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DDivider {
    #[widget_id("d_divider_a")]
    pub a: Divider,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DButton {
    #[widget_id("d_button_a")]
    pub a: Button<Store, String>,
    #[widget_id("d_button_b")]
    pub b: Button<Store, String>,
    #[widget_id("d_button_c")]
    pub c: Button<Store, String>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 34.0)]
pub struct DCheckBox {
    #[widget_id("d_checkbox_a")]
    pub a: PairCheck,
    #[widget_id("d_checkbox_b")]
    pub b: PairCheck,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 34.0)]
pub struct DSwitch {
    #[widget_id("d_switch_a")]
    pub a: PairSwitch,
    #[widget_id("d_switch_b")]
    pub b: PairSwitch,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 34.0)]
pub struct DRadio {
    #[widget_id("d_radio_a")]
    pub a: PairRadio,
    #[widget_id("d_radio_b")]
    pub b: PairRadio,
    #[widget_id("d_radio_c")]
    pub c: PairRadio,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DSlider {
    #[widget_id("d_slider_a")]
    pub a: Slider,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DTextInput {
    #[widget_id("d_textinput_a")]
    pub a: TextInput<String>,
}

/// M81/T81.6: a one-line field seeded right to left (`TEXTINPUT_RTL`), so
/// a `shaping` build's live drive and `--demo` have a run the shaper lays
/// out — no other catalogue string needs it.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DTextInputRtl {
    #[widget_id("d_textinput_rtl")]
    pub a: TextInput<String>,
}

/// M45/T45.7: the multi-line field, on the stage so the drive harness
/// can paste into it (`scripts/drive/widgets/text_and_slider.py`).
#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DTextArea {
    #[widget_id("d_textarea_a")]
    pub a: TextArea<String>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DProgressBar {
    #[widget_id("d_progress_a")]
    pub a: ProgressBar,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DSpinner {
    #[widget_id("d_spinner_a")]
    pub a: Spinner,
    #[widget_id("d_spinner_b")]
    pub b: Spinner,
    #[widget_id("d_spinner_c")]
    pub c: Spinner,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DSkeleton {
    #[widget_id("d_skeleton_a")]
    pub a: Skeleton,
    #[widget_id("d_skeleton_b")]
    pub b: Skeleton,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DBarChart {
    #[widget_id("d_bar_a")]
    pub a: BarChart<10>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DLineChart {
    #[widget_id("d_line_a")]
    pub a: LineChart<10>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 12.0)]
pub struct DPieChart {
    #[widget_id("d_pie_a")]
    pub a: PieChart<5>,
}

/// Every demo, as **one enum**.
///
/// `#[derive(StaticTree)]` on an enum is a variant switch: each variant
/// gets its own range of the node table, inactive variants are zeroed
/// rather than left stale, and `Handlers<S>` forwards to the active one.
/// So a demo on the stage is wired to the application exactly as a
/// typed field was.
///
/// **This is what the file wanted from the start** and could not have
/// until M24/T24.1. Before that the cascade read a node's kind and
/// defaults off the *live tree*, and an inactive variant has no live
/// node — so every hidden demo resolved the enum's defaults and painted
/// as a bare text run. The `Option` stack could paper over it by being
/// briefly all-`Some` at cascade time (`fill_all`); an enum holds one
/// variant by definition and has no such moment. `docs/plan-select.md`.
///
/// What it removes: `fill_all`, `clear` and `shown` — 111 lines whose
/// content was the number eighteen, and a `clear` with one field left
/// out was the one bug the `Option` shape made possible. One-of-N is
/// now the type's job.
/// **`clippy::large_enum_variant` is allowed here, and cannot be
/// obeyed.** Its advice is to box the big variant; a `StaticTree` enum
/// lays its *active* variant out in place, in the parent's table, which
/// is the whole point — a widget behind a pointer is the dynamic tree
/// this project exists not to have. The variant that trips it is
/// `DTree`, whose 32 `Branch`es are inline for the same reason
/// (M27/T27.10). The cost is real and is the enum's by design: a
/// one-of-N stage is as large as its largest demo.
/// Declares the enum and, beside it, the kind of every variant's
/// struct — so the list the stylesheet walks ([`DEMO_KINDS`]) cannot
/// drift from the enum: they are one declaration.
/// A variant may carry `#[cfg(..)]` (M83/T83.6's `ShaderView`, behind the
/// `shader` feature), which applies to its kind in [`DEMO_KINDS`] too.
macro_rules! demos {
    ($($(#[$m:meta])* $v:ident($t:ident)),* $(,)?) => {
        #[allow(clippy::large_enum_variant)]
        #[derive(StaticTree)]
        pub enum Demo {
            $($(#[$m])* $v($t)),*
        }

        /// Every demo struct's kind, in `Demo`'s order — M56. The sheet
        /// sets each to `Shrink` so the stage can centre what a demo
        /// actually draws (`stylesheet()` says why it has to).
        pub const DEMO_KINDS: &[&str] = &[$($(#[$m])* <$t as fulgurite::widget::Widget>::KIND),*];
    };
}

demos! {
    Label(DLabel),
    Selectable(DSelectable),
    Badge(DBadge),
    Chip(DChip),
    Avatar(DAvatar),
    Icon(DIcon),
    Divider(DDivider),
    Button(DButton),
    CheckBox(DCheckBox),
    Switch(DSwitch),
    Radio(DRadio),
    Slider(DSlider),
    TextInput(DTextInput),
    TextInputRtl(DTextInputRtl),
    TextArea(DTextArea),
    Progress(DProgressBar),
    Spinner(DSpinner),
    Skeleton(DSkeleton),
    Bar(DBarChart),
    Line(DLineChart),
    Pie(DPieChart),
    Card(DCard),
    Pin(DPin),
    Pop(DPop),
    Toast(DToast),
    Tooltip(DTooltip),
    Number(DNumberInput),
    Range(DRangeSlider),
    Search(DSearchField),
    Tabs(DTabs),
    Bottom(DBottomNav),
    Rail(DNavigationRail),
    AppBar(DAppBar),
    Pull(DPullToRefresh),
    Modal(DModal),
    Sheet(DSheet),
    Drawer(DDrawer),
    Wrap(DWrap),
    Grid(DGrid),
    Split(DSplitPane),
    Accordion(DAccordion),
    PickList(DPickList),
    Select(DSelect),
    Combobox(DCombobox),
    Menu(DMenu),
    ContextMenu(DContextMenu),
    MenuBar(DMenuBar),
    PaneGrid(DPaneGrid),
    RichText(DRichText),
    Markdown(DMarkdown),
    MdLinks(DMdLinks),
    RichTextEditor(DRichTextEditor),
    PaintBox(DPaintBox),
    VectorText(DVectorText),
    #[cfg(feature = "shader")]
    ShaderView(DShaderView),
    ColorPicker(DColorPicker),
    DatePicker(DDatePicker),
    TimePicker(DTimePicker),
    FilePicker(DFilePicker),
    Pagination(DPagination),
    Tree(DTree),
    DataGrid(DDataGrid),
    Scroll(DScrollView),
    Image(DImage),
    Video(DVideo),
    Layout(DLayout),
}

impl Default for Demo {
    fn default() -> Self {
        Demo::Label(DLabel::default())
    }
}

/// How many demos the stage has. Asserted against the catalogue.
// The branch's 52 (M56/M57), main's TextArea and ScrollView (M44,
// M45), M80/T80.4's Selectable and M81/T81.6's right-to-left TextInput; main's second `Select` is not among them — the sidebar replaced
// the picker it stood beside, so the catalogue's own `Select` is the one.
// M82/T82.8's VectorText; M83/T83.6's ShaderView, with the `shader` feature;
// M84/T84.3's Image; M84/T84.8's Video; M85/T85.1's Layout; M85/T85.2's Pin;
// M85/T85.4's Pop; M87/T87.3's LinkedMarkdown; M90/T90.4's ContextMenu;
// M90/T90.5's MenuBar.
pub const DEMOS: usize = 65 + cfg!(feature = "shader") as usize;
