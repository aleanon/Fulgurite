//! The catalogue: every widget the showcase can put on the stage.
//!
//! A `static` table of plain `fn` pointers, which is what lets the
//! sidebar's `Repeat` bind rows without capturing and what lets a hot
//! reload re-supply every entry.

use super::*;

/// One showcased widget.
pub struct Entry {
    /// Group heading, as it appears in the sidebar.
    pub group: &'static str,
    /// Display name.
    pub name: &'static str,
    /// One line on what the demo shows.
    pub blurb: &'static str,
    /// Whether it wants a per-frame tick.
    pub animated: bool,
    /// Put it on the stage, seeded with real data and wired to `Show`.
    pub seed: fn(&mut Show),
    /// A live readout of whatever state the demo carries.
    pub status: fn(&Show) -> String,
}

fn none(_: &Show) -> String {
    String::new()
}

macro_rules! entry {
    ($group:literal, $name:literal, $blurb:literal, $anim:expr, $seed:expr, $status:expr) => {
        Entry {
            group: $group,
            name: $name,
            blurb: $blurb,
            animated: $anim,
            seed: $seed,
            status: $status,
        }
    };
}

/// What one sidebar row is: a group's heading, or entry `k`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavItem {
    Heading(&'static str),
    Entry(usize),
}

/// Sidebar row `i`: a heading wherever the group changes, then the
/// entries under it. A walk over the static table — no allocation, so a
/// bind can call it every frame (M29/T29.5).
pub fn nav_item(i: usize) -> NavItem {
    let mut row = 0;
    for (k, e) in CATALOG.iter().enumerate() {
        if k == 0 || CATALOG[k - 1].group != e.group {
            if row == i {
                return NavItem::Heading(e.group);
            }
            row += 1;
        }
        if row == i {
            return NavItem::Entry(k);
        }
        row += 1;
    }
    NavItem::Entry(CATALOG.len() - 1)
}

/// How many sidebar rows there are: every entry, and one heading per group.
pub fn nav_len() -> usize {
    let groups = (0..CATALOG.len()).filter(|&k| k == 0 || CATALOG[k - 1].group != CATALOG[k].group).count();
    CATALOG.len() + groups
}

/// Put one demo on the stage.
///
/// **No `clear()` first.** An enum is one-of-N by construction, so
/// assigning the new variant *is* removing the old one — the whole
/// reason M24/T24.3 replaced eighteen `Option`s with a switch, and the
/// end of the one bug that shape made possible (a field left out of
/// `clear` left the previous demo underneath the new one).
fn on(s: &mut Show, demo: Demo) {
    s.ui.main.stage.row.demo = demo;
}

/// A veil's body: a title and a live control. One per veil kind,
/// because each is its own type — see `veil_body!` in `stage.rs`.
macro_rules! body_for {
    ($ty:ident, $title:expr) => {{
        let mut l = Label::<String>::default();
        l.set($title.into());
        $ty { title: l, go: confirm_btn() }
    }};
}

/// A veil's Confirm, on its own counter (M91, R-examples-2): `btn`'s
/// `presses` is every button's, so the Button demo's presses read as
/// confirms on the veils.
fn confirm_btn() -> Button<Store, String> {
    let mut b = Button::<Store, String>::default();
    b.label = "Confirm".into();
    b.on_click = Some(|s: &mut Store, _: &EventCtx| s.confirmed += 1);
    b
}

/// Open a veil, because a shut one is absent and a demo of nothing is
/// not a demo.
fn veil<W: fulgurite::widget::Widget, const K: u8>(
    mut v: fulgurite_widgets::Veil<W, K>,
) -> fulgurite_widgets::Veil<W, K> {
    v.open();
    v
}

/// A small file tree, flattened — which is how `Tree` holds one.
const TREE_ROWS: [fulgurite_widgets::Branch; 7] = [
    fulgurite_widgets::Branch::new("crates", 0),
    fulgurite_widgets::Branch::new("fulgurite", 1),
    fulgurite_widgets::Branch::new("src", 2),
    fulgurite_widgets::Branch::new("tests", 2),
    fulgurite_widgets::Branch::new("fulgurite-widgets", 1),
    fulgurite_widgets::Branch::new("docs", 0),
    fulgurite_widgets::Branch::new("README.md", 0),
];

/// One grid row. A plain `fn`, so it cannot capture — which is the whole
/// reason a grid does not own its data.
///
/// **Through `format_into`, not `set(format!(..))`** (M91,
/// R-examples-3): a bind runs for every row on every frame the grid is
/// laid out, and `format!` allocates before `set` can compare, so this
/// cost four Strings a row a frame — the pattern `Repeat::bind`'s rustdoc
/// forbids. `grid_bind_allocs` in `main.rs` holds it at zero.
pub(crate) fn grid_row(r: &mut GridRow, i: usize, _: &()) {
    use fulgurite::bind::{format_into, set_if_changed};
    format_into(&mut r.name.l, format_args!("file-{i:03}.rs"));
    set_if_changed(&mut r.kind.l, ["Source", "Test", "Bench", "Example"][i % 4]);
    format_into(&mut r.size.l, format_args!("{} KB", 1 + i % 97));
    format_into(&mut r.lines.l, format_args!("{}", 40 + (i * 37) % 900));
}

/// What M27/T27.12's rich text says.
const RICH: &str = "A span here is a word, and a word never breaks inside \
itself; the line breaker only ever decides whether the next one fits on \
this line or opens another.";

/// And its markdown. The quote line is M87/T87.2's: its words and bar
/// are drawn in the theme's quote colour, which the drive checks.
const DOC: &str = "# Markdown\n\nHeadings, **bold**, `code` and bullets \
are the subset a user interface actually renders.\n\n- a label\n- an \
identifier\n- a list\n\n> A quote is set apart by a bar and a quieter \
colour.";

/// M87/T87.3's linked markdown: two links among plain words. Each link's
/// text is one word, so the drive can name it with `~=`, which takes no
/// spaces. And M87/T87.4's image: `spin` names [`SPIN`], the id the Image
/// demo registers, through [`md_images`].
const MDLINKS: &str = "Read the [guide](https://fulgurite.example/guide) or the \
[changelog](https://fulgurite.example/changes) before you file an issue.\n\n\
![The showcase's spinning ring](spin)";

/// What the linked markdown's `![..](spin)` names — M87/T87.4: the Image
/// demo's GIF, at its own size. A Markdown passes frame 0, so it is the
/// GIF's first frame, still.
fn md_images() -> [fulgurite_widgets::ImageRef; 1] {
    let g = spin();
    [fulgurite_widgets::ImageRef {
        name: "spin",
        id: SPIN,
        size: fulgurite::desc::Size { w: g.w as f32, h: g.h as f32 },
    }]
}

/// The linked markdown demo's widget, its image resolved.
fn md_links() -> LinkedMarkdown<Store> {
    let mut m = LinkedMarkdown::linked(MDLINKS);
    m.on_link = Some(follow_link);
    m.set_images(&md_images());
    m
}

/// The link demo's handler: which link, from `ctx.row` — the readout looks
/// its target up in [`MDLINKS`] with `link_target`, since a handler is
/// handed the store and not the tree.
fn follow_link(s: &mut Store, cx: &EventCtx) {
    s.link = cx.row.map(|n| n as usize);
}

/// **The showcase's shader table** -- M83/T83.6, behind its `shader`
/// feature. One entry: a vertical blend between two colours packed one per
/// `u32` (R, G, B, A in byte order, which `unpack4x8unorm` reads), the
/// 16-byte block below. Registered by `program()` through
/// `Program::shaders`; the id a `ShaderView` names is its index here.
#[cfg(feature = "shader")]
pub static SHADERS: [fulgurite_shell::shader::ShaderDesc; 1] = [fulgurite_shell::shader::ShaderDesc::new(
    "blend",
    "struct U { top: u32, bottom: u32, _pad: vec2<u32> }
     @group(0) @binding(1) var<uniform> u: U;
     @fragment fn fs_main(in: FulguriteVarying) -> @location(0) vec4<f32> {
         return mix(unpack4x8unorm(u.top), unpack4x8unorm(u.bottom), clamp(in.local.y, 0.0, 1.0));
     }",
    16,
)];

/// The `ShaderView` demo: `SHADERS[0]` from the stage's accent to its
/// surface, 320 x 120. Its fallback is the same blend as a linear gradient,
/// so the software backend shows what the GPU would.
#[cfg(feature = "shader")]
fn shader_view() -> fulgurite_widgets::ShaderView<16> {
    let (top, bottom) = (Color(0x25, 0x63, 0xeb, 0xff), Color(0x93, 0xc5, 0xfd, 0xff));
    let mut v = fulgurite_widgets::ShaderView::new(fulgurite::display::ShaderId(0), blend).sized(320.0, 120.0);
    v.set_uniforms(&[top.0, top.1, top.2, top.3, bottom.0, bottom.1, bottom.2, bottom.3, 0, 0, 0, 0, 0, 0, 0, 0]);
    v.set_label("A blue blend");
    v
}

/// The demo's fallback: `SHADERS[0]`'s blend as a vertical linear gradient
/// from the block's two packed colours.
#[cfg(feature = "shader")]
fn blend(out: &mut dyn fulgurite::Painter, r: [f32; 4], u: &[u8]) {
    if let [r0, g0, b0, a0, r1, g1, b1, a1, ..] = *u {
        out.gradient(
            r,
            fulgurite::display::Stops::two(Color(r0, g0, b0, a0), Color(r1, g1, b1, a1)),
            fulgurite::display::GradShape::Linear { angle: core::f32::consts::FRAC_PI_2 },
            0.0,
        );
    }
}

/// The `PaintBox` demo's callback: a `fn`, which is the whole point. A
/// sparkline of lines and dots, then (M82/T82.5) a star and an arc drawn
/// as paths over it.
fn sparkline(out: &mut dyn fulgurite::Painter, r: [f32; 4]) {
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    let pts = [0.25f32, 0.55, 0.35, 0.8, 0.6, 0.95, 0.45, 0.7];
    let ink = fulgurite::Color(0x25, 0x63, 0xeb, 0xff);
    let step = w / (pts.len() - 1) as f32;
    for k in 1..pts.len() {
        out.line(
            fulgurite::Point { x: r[0] + step * (k - 1) as f32, y: r[3] - h * pts[k - 1] },
            fulgurite::Point { x: r[0] + step * k as f32, y: r[3] - h * pts[k] },
            2.0,
            ink,
        );
    }
    for (k, p) in pts.iter().enumerate() {
        let (x, y) = (r[0] + step * k as f32, r[3] - h * p);
        out.rounded_rect([x - 3.0, y - 3.0, x + 3.0, y + 3.0], ink, 3.0);
    }
    paths(out, r);
}

/// M82/T82.5: a filled star and a stroked arc, each built once in a unit
/// frame and placed by its transform — `Painter::path`'s `xf` scales and
/// moves the points, and the stroke's width stays in px.
///
/// `scripts/drive/widgets/rich.py`'s star check recomputes the star
/// from these numbers (`STAR_*`), so the two must move together.
fn paths(out: &mut dyn fulgurite::Painter, r: [f32; 4]) {
    use fulgurite::display::{PathEl, PathPaint};
    use fulgurite::Point;
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    let none = fulgurite::Color(0, 0, 0, 0);
    // A quarter circle of radius 1, as one cubic.
    let k = 0.552_284_8;
    let arc = [
        PathEl::Move(Point { x: 1.0, y: 0.0 }),
        PathEl::Cubic(Point { x: 1.0, y: k }, Point { x: k, y: 1.0 }, Point { x: 0.0, y: 1.0 }),
    ];
    let ar = 0.3 * w.min(h);
    out.path(
        &arc,
        [ar, 0.0, 0.0, -ar, r[0] + 0.12 * w, r[1] + 0.85 * h],
        PathPaint { fill: none, stroke: fulgurite::Color(0x05, 0x96, 0x69, 0xff), width: 3.0 },
    );
    let mut star = [PathEl::Close; 11];
    for (i, e) in star.iter_mut().take(10).enumerate() {
        let rr = if i % 2 == 0 { 1.0 } else { STAR_INNER };
        let a = -core::f32::consts::FRAC_PI_2 + i as f32 * core::f32::consts::PI / 5.0;
        let p = Point { x: rr * a.cos(), y: rr * a.sin() };
        *e = if i == 0 { PathEl::Move(p) } else { PathEl::Line(p) };
    }
    let sr = STAR_RADIUS * w.min(h);
    out.path(
        &star,
        [sr, 0.0, 0.0, sr, r[0] + STAR_X * w, r[1] + 0.5 * h],
        PathPaint { fill: STAR_INK, stroke: none, width: 0.0 },
    );
}

/// The star's centre (a fraction of the box's width; it is centred
/// vertically), its outer radius (a fraction of the box's shorter side),
/// its inner radius (a fraction of the outer) and its colour.
///
/// **The colour reads at 3:1 on both palettes' ground** — M82/T82.8. It was
/// `#c2410c`, 5.18:1 on the light ground and **2.67:1** on the dark one,
/// which nothing judged until the D4 walk (`every_demo_text_reads_in_both_palettes`)
/// learned to read path ink; `#e14d0a` is 3.99:1 and 3.47:1.
const STAR_X: f32 = 0.78;
const STAR_RADIUS: f32 = 0.38;
const STAR_INNER: f32 = 0.4;
const STAR_INK: fulgurite::Color = fulgurite::Color(0xe1, 0x4d, 0x0a, 0xff);

/// What M27/T27.11's file picker lists.
const FILES: [&str; 7] = [
    "Cargo.toml",
    "AGENT.md",
    "justfile",
    "lib.rs",
    "main.rs",
    "style.rs",
    "widget.rs",
];

/// The options M27/T27.9's three demos share.
pub(crate) const FRUIT: [&str; 6] =
    ["Apple", "Banana", "Cherry", "Damson", "Elderberry", "apricot"];
const COMMANDS: [&str; 4] = ["Cut", "Copy", "Paste", "Select all"];

/// What M90/T90.4's context menu offers: data, with the ids `on_menu`
/// hears. Paste is enabled once Cut or Copy has run (`refresh`).
pub(crate) const CONTEXT: [fulgurite::menu::MenuEntry; 4] = {
    use fulgurite::menu::MenuEntry;
    use fulgurite::{Key, Mods};
    [
        MenuEntry::new("Cut", 1).accel(Key::Char('x'), Mods::CTRL),
        MenuEntry::new("Copy", 2).accel(Key::Char('c'), Mods::CTRL),
        MenuEntry::new("Paste", 3).accel(Key::Char('v'), Mods::CTRL),
        MenuEntry::new("Delete", 4).accel(Key::Delete, Mods::NONE),
    ]
};

// ANCHOR: menu_bar_data
/// What M90/T90.5's menu bar offers — one table, read by the bar and by
/// the program's accelerators (`Program::menu` in `main.rs`). Edit's Paste
/// (flattened entry 5) is enabled once Copy has run.
const BAR_FILE: [fulgurite::menu::MenuEntry; 3] = {
    use fulgurite::menu::MenuEntry;
    use fulgurite::{Key, Mods};
    [
        MenuEntry::new("New", 11).accel(Key::Char('n'), Mods::CTRL),
        MenuEntry::new("Open", 12).accel(Key::Char('o'), Mods::CTRL),
        MenuEntry::new("Save", 13).accel(Key::Char('s'), Mods::CTRL),
    ]
};
const BAR_EDIT: [fulgurite::menu::MenuEntry; 3] = {
    use fulgurite::menu::MenuEntry;
    use fulgurite::{Key, Mods};
    [
        MenuEntry::new("Undo", 21).accel(Key::Char('z'), Mods::CTRL),
        MenuEntry::new("Copy", 22).accel(Key::Char('c'), Mods::CTRL),
        MenuEntry::new("Paste", 23).accel(Key::Char('v'), Mods::CTRL),
    ]
};
const BAR_VIEW: [fulgurite::menu::MenuEntry; 2] = {
    use fulgurite::menu::MenuEntry;
    use fulgurite::Key;
    [MenuEntry::new("Reload", 31).accel(Key::F(5), fulgurite::Mods::NONE), MenuEntry::new("Full screen", 32)]
};
pub(crate) const MENU_BAR: [fulgurite::menu::MenuSection; 3] = [
    fulgurite::menu::MenuSection { title: "File", entries: &BAR_FILE },
    fulgurite::menu::MenuSection { title: "Edit", entries: &BAR_EDIT },
    fulgurite::menu::MenuSection { title: "View", entries: &BAR_VIEW },
];
/// Edit's Paste, in flattened order.
pub(crate) const BAR_PASTE: usize = 5;
// ANCHOR_END: menu_bar_data

/// The label of the menu bar's entry `id`.
fn bar_label(id: u32) -> &'static str {
    MENU_BAR.iter().flat_map(|s| s.entries.iter()).find(|e| e.id == id).map_or("?", |e| e.label)
}

/// A `Menu` is seeded **open**, because it has no trigger and a closed
/// one shows nothing at all.
///
/// A `PickList` and a `Combobox` are seeded **closed**, which is how
/// anyone meets one — and is also the only state in which pressing the
/// trigger works: `dispatch_overlaid` dismisses every overlay on a press
/// that misses them all and *consumes* it, which is `Select`'s
/// documented dropdown behaviour and takes the press a combobox's field
/// needs. `crates/fulgurite-widgets/tests/focus_overlay.rs` pins both
/// halves.
fn opened<const K: u8, const N: usize>(mut c: fulgurite_widgets::Chooser<K, N>) -> fulgurite_widgets::Chooser<K, N> {
    c.open();
    c
}

/// The same for a picker: a demo that shows its cells.
fn shown<const K: u8>(mut p: fulgurite_widgets::Picker<K, 0>) -> fulgurite_widgets::Picker<K, 0> {
    p.open();
    p
}

/// The `Select` demo: controlled, so opening, dismissal and a choice all
/// write `Store`, and `refresh` puts them on the tree.
fn select_demo() -> fulgurite_widgets::select::Select<Store, ()> {
    let mut d = fulgurite_widgets::select::Select::new(FRUIT.len(), 30.0, bind_fruit);
    d.trigger.on_click = Some(|s: &mut Store, _: &EventCtx| s.select_open = true);
    d.on_dismiss = Some(|s: &mut Store, _: &EventCtx| s.select_open = false);
    d
}

/// One option. **Writes the label only when it differs**: a bind is
/// steady-state code and runs every frame, so an unconditional
/// `String` write would allocate per row per frame (M29/T29.5).
fn bind_fruit(r: &mut fulgurite_widgets::select::Row<Store>, i: usize, _: &()) {
    if r.label != FRUIT[i] {
        r.label.clear();
        r.label.push_str(FRUIT[i]);
    }
    r.on_click = Some(|s: &mut Store, cx: &EventCtx| {
        s.pick = cx.row.map_or(0, |r| r as usize).min(FRUIT.len() - 1);
        s.select_open = false;
    });
}

/// The chip demo's tags, and one `fn` per chip — a handler cannot capture
/// which it is (M57/B2, C2's shape).
const CHIP_TAGS: [&str; 3] = ["rust", "systems", "no_std"];
fn tag(t: &str, on: bool, f: fn(&mut Store, &EventCtx)) -> Chip<String, Store> {
    let mut c = Chip::<String, Store>::new(t.into());
    c.selected = on;
    c.on_click = Some(f);
    c
}
fn tag_0(s: &mut Store, _: &EventCtx) {
    s.tags ^= 1;
}
fn tag_1(s: &mut Store, _: &EventCtx) {
    s.tags ^= 2;
}
fn tag_2(s: &mut Store, _: &EventCtx) {
    s.tags ^= 4;
}
/// The toast demo's button (M57/B34): the application asks, and
/// `refresh` shows the toast for `TOAST_MS`.
fn show_toast(s: &mut Store, _: &EventCtx) {
    s.toast_request = true;
    s.toasts += 1;
}
pub const TOAST_MS: f32 = 3000.0;

fn remove_tag(s: &mut Store, _: &EventCtx) {
    s.removed += 1;
}

fn chip(t: &str) -> Chip<String, Store> {
    Chip::<String, Store>::new(t.into())
}

fn gbadge(t: &str) -> Badge<String> {
    Badge::<String>::new(t.into())
}

fn scroll_rows() -> ScrollRows {
    let mut r = ScrollRows::default();
    for (k, b) in [
        &mut r.r0, &mut r.r1, &mut r.r2, &mut r.r3, &mut r.r4, &mut r.r5,
        &mut r.r6, &mut r.r7, &mut r.r8, &mut r.r9, &mut r.r10, &mut r.r11,
    ]
    .into_iter()
    .enumerate()
    {
        *b = btn(&format!("row {}", k + 1));
    }
    r
}

/// The Pop demo's rows: four buttons, then the pop (M85/T85.4).
fn pop_rows() -> PopRows {
    let mut r = PopRows::default();
    for (k, b) in [&mut r.r0, &mut r.r1, &mut r.r2, &mut r.r3]
        .into_iter()
        .enumerate()
    {
        *b = btn(&format!("row {}", k + 1));
    }
    r.item = Pop::new(PopImage { text: lbl_of("loads when it scrolls into view") });
    r.item.on_view = Some(pop_seen);
    r
}

/// The Pop demo's `on_view`: in view is loaded, and stays loaded.
fn pop_seen(s: &mut Store, ctx: &EventCtx) {
    if let fulgurite::Event::Visibility { visible: true } = ctx.event {
        s.pop_loaded = true;
    }
}

fn lbl_of(t: &str) -> Label<String> {
    let mut l = Label::<String>::default();
    l.set(t.into());
    l
}

/// One accordion section. The first is opened by the entry, so the demo
/// shows both states at once — this comment said so, and until M57/C7 no
/// section started open.
fn section(title: &str, body: &str, open: bool) -> Collapsible<Label<String>, String> {
    let mut c = Collapsible::new(title.into(), lbl_of(body));
    c.set_open(open);
    c
}

/// A `Button` wired to the press counter.
fn btn(label: &str) -> Button<Store, String> {
    let mut b = Button::<Store, String>::default();
    b.label = label.into();
    b.on_click = Some(|s: &mut Store, _: &EventCtx| s.presses += 1);
    b
}

/// A toggle whose press runs `on_toggle`. **`on` is a copy**: `refresh`
/// writes the store's value back every frame (M57/C2). Seeding it once
/// and never again was how the demos flipped the store and left the
/// drawn boxes as they were (`docs/widget-audit.md`, CheckBox).
fn toggle<const K: u8>(on_: bool, on_toggle: fn(&mut Store, &EventCtx)) -> Toggle<Store, K> {
    Toggle::<Store, K> { on: on_, on_toggle: Some(on_toggle), ..Default::default() }
}

/// The `Label` demo's paragraph: long enough to wrap to several lines in
/// its 320 px demo, so a line height shows as a taller box (M80/T80.2).
// The same paragraph is cut to one line by the "ellipsis" switch
// (M80/T80.3), which is why it is longer than its 320 px box.
pub const LABEL_PROSE: &str = "The quick brown fox jumps over the lazy dog, \
    and every line of this paragraph moves when the line height changes.";

/// The `Selectable` demo's paragraph (M80/T80.4): several lines in its
/// 320 px box, so a drag can cross one.
pub const SELECTABLE_PROSE: &str = "Drag across these words to select them, then copy. \
    A double click takes one word, a triple click the whole paragraph.";

/// The right-to-left field's seed (M81/T81.6): `שלום world 123`.
pub const TEXTINPUT_RTL: &str = "\u{5e9}\u{5dc}\u{5d5}\u{5dd} world 123";

/// The `Label` demo's switch: 1.5× line height, applied by the program's
/// `style_by` (M80/T80.2).
fn flip_spacing(s: &mut Store, _: &EventCtx) {
    s.spaced = !s.spaced;
}

/// The `Label` demo's second switch: one line, cut with an ellipsis, by
/// the same `style_by` (M80/T80.3).
fn flip_ellipsis(s: &mut Store, _: &EventCtx) {
    s.ellipsis = !s.ellipsis;
}

fn flip_a(s: &mut Store, _: &EventCtx) {
    s.flag = !s.flag;
}
fn flip_b(s: &mut Store, _: &EventCtx) {
    s.flag_b = !s.flag_b;
}
/// One `fn` per option: a handler cannot capture which it is (a `fn`
/// pointer, so it survives a reload), so each writes its own index.
fn choose_0(s: &mut Store, _: &EventCtx) {
    s.choice = 0;
}
fn choose_1(s: &mut Store, _: &EventCtx) {
    s.choice = 1;
}
fn choose_2(s: &mut Store, _: &EventCtx) {
    s.choice = 2;
}

/// The radio demo's options, by index.
pub const COLOURS: [&str; 3] = ["Red", "Green", "Blue"];

/// Everything on the stage, in sidebar order: **each group contiguous and
/// named once** — `tests::each_group_appears_once` holds that, because the
/// sidebar prints a heading where the group changes (M56).
pub static CATALOG: &[Entry] = &[
    entry!("Text", "Label", "Text that wraps, at the face's spacing or a line height.",
        false,
        |s| on(s, Demo::Label(DLabel {
            spacing: Labelled::new(toggle(s.store.spaced, flip_spacing), "1.5× line height"),
            ellipsis: Labelled::new(toggle(s.store.ellipsis, flip_ellipsis), "One line, with an ellipsis"),
            a: { let mut l = Label::<String>::default(); l.set(LABEL_PROSE.into()); l } })),
        |s| format!(
            "line height: {}; overflow: {}",
            if s.store.spaced { "1.5×" } else { "the face's" },
            if s.store.ellipsis { "ellipsis" } else { "wrap" }
        )),
    // ANCHOR: selectable
    entry!("Text", "Selectable", "Read-only text: drag to select, then copy.",
        false,
        |s| on(s, Demo::Selectable(DSelectable {
            a: { let mut t = Selectable::<String>::default(); t.label.set(SELECTABLE_PROSE.into()); t.select_all(); t } })),
        |s| match &s.ui.main.stage.row.demo {
            Demo::Selectable(d) => match d.a.selected_str() {
                Some(t) => format!("selected: {} chars", t.chars().count()),
                None => "selected: nothing".into(),
            },
            _ => String::new(),
        }),
    // ANCHOR_END: selectable
    entry!("Text", "Badge", "A count, a status and a tag.",
        false,
        |s| on(s, Demo::Badge(DBadge {
            a: Badge::new("3".into()), b: Badge::new("12".into()), c: Badge::new("99+".into()) })),
        none),
    entry!("Text", "Chip", "Filter tags: click to select, × to remove.",
        false,
        |s| on(s, Demo::Chip(DChip {
            a: tag("rust", s.store.tags & 1 != 0, tag_0), b: tag("systems", s.store.tags & 2 != 0, tag_1),
            c: { let mut c = tag("no_std", s.store.tags & 4 != 0, tag_2); c.removable = true; c.on_remove = Some(remove_tag); c } })),
        |s| format!("selected: {} · removed: {}", CHIP_TAGS.iter().enumerate().filter(|(k, _)| s.store.tags & (1 << k) != 0).map(|(_, t)| *t).collect::<Vec<_>>().join(" "), s.store.removed)),
    entry!("Text", "Avatar", "Initials, trimmed on a char boundary.",
        false,
        |s| on(s, Demo::Avatar(DAvatar {
            a: Avatar::new("ÅB".into()), b: Avatar::new("JD".into()), c: Avatar::new("K".into()) })),
        none),
    entry!("Text", "Icon", "All nine marks, drawn from primitives.",
        false,
        |s| on(s, Demo::Icon(DIcon {
            a: Icon::new(Symbol::Play), b: Icon::new(Symbol::Pause), c: Icon::new(Symbol::Stop),
            d: Icon::new(Symbol::Check), e: Icon::new(Symbol::Close), f: Icon::new(Symbol::Down),
            g: Icon::new(Symbol::Plus), h: Icon::new(Symbol::Minus), i: Icon::new(Symbol::Search) })),
        none),
    entry!("Text", "Divider", "A hairline; its thickness is its style's.",
        false,
        |s| on(s, Demo::Divider(DDivider { a: Divider::default() })),
        none),
    entry!("Text", "RichText", "Words that wrap, and a span is a word.",
        false,
        |s| on(s, Demo::RichText(DRichText { a: RichText::new(RICH) })),
        none),
    entry!("Text", "Markdown", "Headings, bold, code, bullets, quotes.",
        false,
        |s| on(s, Demo::Markdown(DMarkdown { a: Markdown::new(DOC) })),
        none),
    entry!("Text", "LinkedMarkdown", "Links that run the application's handler, and an image.",
        false,
        |s| on(s, Demo::MdLinks(DMdLinks { a: md_links() })),
        |s| s.store.link.and_then(|n| fulgurite_widgets::link_target(MDLINKS, n)).map(|t| format!("link: {t}")).unwrap_or_default()),
    entry!("Text", "RichTextEditor", "Type markup; see it rendered.",
        false,
        |s| on(s, Demo::RichTextEditor(DRichTextEditor {
            a: RichTextEditor::new("# Title\n\nSome **bold** and `code`.") })),
        none),
    entry!("Text", "PaintBox", "A box the application draws into.",
        false,
        |s| on(s, Demo::PaintBox(DPaintBox { a: PaintBox::new(sparkline) })),
        none),
    // ANCHOR: vectortext
    entry!("Text", "VectorText", "Text drawn as outlines, at any angle.",
        false,
        |s| on(s, Demo::VectorText(DVectorText {
            a: VectorText::new("Level", 0.0),
            b: VectorText::new("Tilted", 30.0),
            c: VectorText::new("Vertical", 90.0) })),
        none),
    // ANCHOR_END: vectortext
    // M83/T83.6: with the `shader` feature. The GPU runs `SHADERS[0]`; the
    // default software backend, `--shot` and every test draw the fallback.
    #[cfg(feature = "shader")]
    entry!("Text", "ShaderView", "A box a custom shader draws; its fallback without one.",
        false,
        |s| on(s, Demo::ShaderView(DShaderView { a: shader_view() })),
        none),
    entry!("Input", "Button", "Three of them, all wired to one counter.",
        false,
        |s| on(s, Demo::Button(DButton { a: btn("Primary"), b: btn("Default"), c: btn("Ghost") })),
        |s| format!("presses: {}", s.store.presses)),
    entry!("Input", "CheckBox", "Two boxes, each bound to its own flag.",
        false,
        |s| on(s, Demo::CheckBox(DCheckBox { a: Labelled::new(toggle(s.store.flag, flip_a), "I agree"), b: Labelled::new(toggle(s.store.flag_b, flip_b), "Send updates") })),
        |s| format!("checked: {} {}", s.store.flag, s.store.flag_b)),
    entry!("Input", "Switch", "The same two states, as a sliding pill.",
        false,
        |s| on(s, Demo::Switch(DSwitch { a: Labelled::new(toggle(s.store.flag, flip_a), "Wi-Fi"), b: Labelled::new(toggle(s.store.flag_b, flip_b), "Bluetooth") })),
        |s| format!("on: {} {}", s.store.flag, s.store.flag_b)),
    entry!("Input", "Radio", "One of three; the choice lives in the app.",
        false,
        |s| on(s, Demo::Radio(DRadio { a: Labelled::new(toggle(s.store.choice == 0, choose_0), "Red"), b: Labelled::new(toggle(s.store.choice == 1, choose_1), "Green"), c: Labelled::new(toggle(s.store.choice == 2, choose_2), "Blue") })),
        |s| format!("selected: {}", COLOURS[s.store.choice])),
    entry!("Input", "Slider", "Drag it, or focus it and use the arrows.",
        false,
        |s| on(s, Demo::Slider(DSlider { a: Slider::new(s.store.fraction) })),
        |s| format!("value: {:.2}", s.store.fraction)),
    entry!("Input", "TextInput", "One line, editable. Click it and type.",
        false,
        |s| on(s, Demo::TextInput(DTextInput { a: { let mut t = TextInput::<String>::default(); t.set_str("type here"); t } })),
        none),
    // M81/T81.6: the field right to left. Hebrew first, so the paragraph
    // is right to left; then Latin and digits, which run left to right
    // inside it -- so its logical end is at the visual left.
    entry!("Input", "TextInput RTL", "Right to left: Hebrew, then Latin and digits. Click its left end and type.",
        false,
        |s| on(s, Demo::TextInputRtl(DTextInputRtl { a: { let mut t = TextInput::<String>::default(); t.set_str(TEXTINPUT_RTL); t } })),
        none),
    entry!("Input", "TextArea", "Several lines, editable. Enter breaks a line; a paste keeps its lines.",
        false,
        |s| on(s, Demo::TextArea(DTextArea { a: { let mut t = TextArea::<String>::default(); t.set_str("first line"); t } })),
        none),
    entry!("Input", "ColorPicker", "Six hues, four lightnesses.",
        false,
        |s| on(s, Demo::ColorPicker(DColorPicker { a: ColorPicker::new() })),
        none),
    entry!("Input", "DatePicker", "A month; the arrows page it.",
        false,
        |s| on(s, Demo::DatePicker(DDatePicker { a: shown(DatePicker::new()) })),
        none),
    entry!("Input", "TimePicker", "Twenty-four hours over twelve marks.",
        false,
        |s| on(s, Demo::TimePicker(DTimePicker { a: TimePicker::new() })),
        none),
    entry!("Input", "FilePicker", "A list of names the application owns.",
        false,
        |s| on(s, Demo::FilePicker(DFilePicker {
            a: FilePicker::new().with_files(FILES) })),
        none),
    entry!("Choice", "PickList", "Press it; pick one of six.",
        false,
        |s| on(s, Demo::PickList(DPickList { a: PickList::new(FRUIT) })),
        none),
    entry!("Choice", "Select", "A dropdown the application opens, closes and fills.",
        false,
        |s| on(s, Demo::Select(DSelect { a: select_demo() })),
        |s| format!("selected: {}", FRUIT[s.store.pick])),
    entry!("Choice", "Combobox", "The same list, filtered as you type.",
        false,
        |s| on(s, Demo::Combobox(DCombobox { a: Combobox::new(FRUIT) })),
        none),
    entry!("Choice", "Menu", "A command list with no trigger.",
        false,
        |s| on(s, Demo::Menu(DMenu {
            open: { let mut b = btn("Commands"); b.on_click = Some(|s: &mut Store, _: &EventCtx| s.menu_open = true); b },
            a: opened(Menu::new(COMMANDS)) })),
        |s| format!("ran: {}", s.store.command.map_or("nothing yet", |k| COMMANDS[k]))),
    // ANCHOR: context_menu
    // M90/T90.4: the menu is data and a choice is its id, which the
    // program's `on_menu` hook records (`main.rs`); the readout names it.
    entry!("Choice", "ContextMenu", "Right-click it, or focus it and press Shift+F10.",
        false,
        |s| {
            s.store.context = None;
            s.store.clipped = false;
            on(s, Demo::ContextMenu(DContextMenu { a: ContextMenu::new(btn("Right-click me"), &CONTEXT) }))
        },
        |s| match s.store.context {
            Some(id) => format!("chose: {} (id {id})", CONTEXT.iter().find(|e| e.id == id).map_or("?", |e| e.label)),
            None => "chose: nothing yet".into(),
        }),
    // ANCHOR_END: context_menu
    // ANCHOR: menu_bar
    // M90/T90.5: the bar is drawn from `MENU_BAR`, which the program also
    // installs with `Program::menu`, so Ctrl+S works with or without the
    // bar's menu open; both routes end in `on_menu` (`main.rs`).
    entry!("Choice", "MenuBar", "Click a title, or press Ctrl+S.",
        false,
        |s| {
            s.store.bar = None;
            s.store.bar_clipped = false;
            on(s, Demo::MenuBar(DMenuBar { a: MenuBar::new(&MENU_BAR) }))
        },
        |s| match s.store.bar {
            Some(id) => format!("chose: {} (id {id})", bar_label(id)),
            None => "chose: nothing yet".into(),
        }),
    // ANCHOR_END: menu_bar
    entry!("Fields", "NumberInput", "Arrows step it; letters are refused.",
        false,
        |s| on(s, Demo::Number(DNumberInput { a: NumberInput::new(s.store.fraction * 10.0, 0.0, 10.0, 0.5) })),
        |s| format!("value: {:.2}", s.store.fraction * 10.0)),
    entry!("Fields", "RangeSlider", "Two handles that cannot cross.",
        false,
        |s| on(s, Demo::Range(DRangeSlider { a: RangeSlider::new(0.25, 0.75) })),
        |s| format!("range: {:.2}..{:.2}", s.store.range.0, s.store.range.1)),
    entry!("Fields", "SearchField", "A magnifier, then the text.",
        false,
        |s| on(s, Demo::Search(DSearchField { a: SearchField::new("search") })),
        none),
    entry!("Progress", "ProgressBar", "Determinate, driven by the tick.",
        true,
        |s| on(s, Demo::Progress(DProgressBar { a: ProgressBar::new(s.store.phase) })),
        |s| format!("{:.0}%", s.store.phase * 100.0)),
    entry!("Progress", "Spinner", "Three phases of the same ring.",
        true,
        |s| on(s, Demo::Spinner(DSpinner {
            a: Spinner::new(s.store.phase), b: Spinner::new(s.store.phase + 0.33), c: Spinner::new(s.store.phase + 0.66) })),
        |s| format!("phase {:.2}", s.store.phase)),
    entry!("Progress", "Skeleton", "A placeholder with a travelling highlight.",
        true,
        |s| on(s, Demo::Skeleton(DSkeleton { a: Skeleton::new(s.store.phase), b: Skeleton::new(s.store.phase) })),
        |s| format!("phase {:.2}", s.store.phase)),
    entry!("Charts", "BarChart", "Bars on a scale; hover one for its value.",
        false,
        |s| on(s, Demo::Bar(DBarChart { a: { let mut c = BarChart::new(SAMPLE); c.axes = true; c.labels = SAMPLE_LABELS; c } })),
        none),
    entry!("Charts", "LineChart", "The same points as a line; hover one.",
        false,
        |s| on(s, Demo::Line(DLineChart { a: { let mut c = LineChart::new(SAMPLE); c.axes = true; c.labels = SAMPLE_LABELS; c } })),
        none),
    entry!("Charts", "PieChart", "Proportions of a whole, as a ring.",
        false,
        |s| on(s, Demo::Pie(DPieChart { a: PieChart::new(&[5.0, 3.0, 2.0, 1.5, 1.0]) })),
        none),
    entry!("Surface", "Card", "A raised panel with a live control on it.",
        false,
        |s| on(s, Demo::Card(DCard { a: Card::new(CardBody {
            title: { let mut l = Label::<String>::default(); l.set("Storage".into()); l },
            go: btn("Manage"),
        }) })),
        |s| format!("presses: {}", s.store.presses)),
    entry!("Surface", "Pin", "A button pinned at an offset inside its box.",
        false,
        |s| on(s, Demo::Pin(DPin { a: Pin::new(PinBody { go: btn("Pinned") }, 112.0, 64.0) })),
        |s| format!("presses: {}", s.store.presses)),
    // M85/T85.4: a placeholder below the fold of a short view; scrolling
    // it into view tells the application, which "loads" it.
    entry!("Surface", "Pop", "A placeholder that loads when it scrolls into view.",
        false,
        |s| {
            s.store.pop_loaded = false;
            on(s, Demo::Pop(DPop { a: ScrollView::new(pop_rows()) }))
        },
        |s| (if s.store.pop_loaded { "loaded" } else { "waiting" }).into()),
    entry!("Surface", "Toast", "A transient message, in two lengths.",
        false,
        |s| on(s, Demo::Toast(DToast {
            show: { let mut b = btn("Save"); b.on_click = Some(show_toast); b },
            a: {
                let mut t = Toast::new("Saved".into());
                t.closable = true;
                t.hide();
                let mut p = Popup::new(ToastSlot { t });
                p.anchor = fulgurite_widgets::Anchor::WindowBottom;
                p.open = false;
                p.passive = true;
                p
            },
            b: Toast::new("Could not reach the server — retrying".into()),
        })),
        |s| format!("toasts shown: {}", s.store.toasts)),
    entry!("Surface", "Tooltip", "Hover the button; the tip follows.",
        false,
        |s| on(s, Demo::Tooltip(DTooltip {
            a: Tooltip::new(btn("Hover me"), "Shows while the pointer is over it".into()),
        })),
        |s| format!("presses: {}", s.store.presses)),
    entry!("Navigation", "Tabs", "Four pages; the current one is underlined.",
        false,
        |s| on(s, Demo::Tabs(DTabs { a: Tabs::new(["Overview", "Activity", "Files", "Settings"]) })),
        none),
    entry!("Navigation", "BottomNav", "The same strip, filled instead.",
        false,
        |s| on(s, Demo::Bottom(DBottomNav { a: BottomNav::new(["Home", "Search", "Saved", "Profile"]) })),
        none),
    entry!("Navigation", "NavigationRail", "The same strip again, down the side.",
        false,
        |s| on(s, Demo::Rail(DNavigationRail { a: NavigationRail::new(["Home", "Search", "Saved", "Profile"]) })),
        none),
    entry!("Navigation", "AppBar", "A title between a leading and an action slot.",
        false,
        |s| on(s, Demo::AppBar(DAppBar { a: AppBar::with("Inbox".into(), btn("Back"), btn("Save")) })),
        |s| format!("presses: {}", s.store.presses)),
    entry!("Navigation", "PullToRefresh", "Drag the content down past its top.",
        false,
        |s| on(s, Demo::Pull(DPullToRefresh { a: PullToRefresh::new({ let mut l = Label::<String>::default(); l.set("pull me down".into()); l }) })),
        |s| format!("refreshes: {}", s.store.refreshes)),
    entry!("Overlay", "Modal", "A centred panel over a dimmed window.",
        false,
        |s| on(s, Demo::Modal(DModal { a: veil(Modal::new(body_for!(ModalBody, "Delete this file?"))) })),
        |s| format!("dismissals: {} · confirmed: {}", s.store.dismissals, s.store.confirmed)),
    entry!("Overlay", "Sheet", "The same panel, across the bottom.",
        false,
        |s| on(s, Demo::Sheet(DSheet { a: veil(Sheet::new(body_for!(SheetBody, "Share with"))) })),
        |s| format!("dismissals: {} · confirmed: {}", s.store.dismissals, s.store.confirmed)),
    entry!("Overlay", "Drawer", "And down the side.",
        false,
        |s| on(s, Demo::Drawer(DDrawer { a: veil(Drawer::new(body_for!(DrawerBody, "Navigate"))) })),
        |s| format!("dismissals: {} · confirmed: {}", s.store.dismissals, s.store.confirmed)),
    entry!("Layout", "Wrap", "Six chips that reflow onto a second line.",
        false,
        |s| on(s, Demo::Wrap(DWrap {
            a: chip("alpha"), b: chip("bravo"), c: chip("charlie"),
            d: chip("delta"), e: chip("echo"), f: chip("foxtrot") })),
        none),
    entry!("Layout", "Grid", "The same six, three to a row.",
        false,
        |s| on(s, Demo::Grid(DGrid {
            a: gbadge("1"), b: gbadge("2"), c: gbadge("3"),
            d: gbadge("4"), e: gbadge("5"), f: gbadge("6") })),
        none),
    entry!("Layout", "Layout", "A flexible bar takes its content, up to half; the fill takes the rest.",
        false,
        |s| on(s, Demo::Layout(DLayout {
            flex: Fixed { w: 80.0, h: 32.0 },
            fill: Fixed { w: 0.0, h: 32.0 } })),
        none),
    entry!("Layout", "SplitPane", "Drag the divider between two panes.",
        false,
        |s| on(s, Demo::Split(DSplitPane { a: SplitPane::new(lbl_of("left"), lbl_of("right")) })),
        none),
    entry!("Layout", "Accordion", "Three sections, one open at a time.",
        false,
        |s| on(s, Demo::Accordion(DAccordion {
            a: section("Account", "Your name and email", true),
            b: section("Privacy", "Who can see your activity", false),
            c: section("Advanced", "Developer options", false) })),
        none),
    entry!("Layout", "ScrollView", "Twelve rows in a view for four.",
        false,
        |s| on(s, Demo::Scroll(DScrollView { a: ScrollView::new(scroll_rows()) })),
        |s| match &s.ui.main.stage.row.demo {
            Demo::Scroll(d) => format!("scroll: {:.0} px", d.a.scroll),
            _ => String::new(),
        }),
    entry!("Layout", "PaneGrid", "Four panes, three dividers.",
        false,
        |s| on(s, Demo::PaneGrid(DPaneGrid { a: PaneGrid::new(
            // One word each: a `~text` selector splits its terms on
            // whitespace, so "north west" is two terms and the second
            // is read as a kind. The drive addresses these panes by
            // their text because a bare `Label` carries no id.
            lbl_of("northwest"), lbl_of("northeast"),
            lbl_of("southwest"), lbl_of("southeast")) })),
        none),
    entry!("Data", "Pagination", "Thirty pages; the window follows you.",
        false,
        |s| on(s, Demo::Pagination(DPagination { a: Pagination::new(30) })),
        none),
    entry!("Data", "Tree", "Press a chevron; the subtree folds away.",
        false,
        |s| on(s, Demo::Tree(DTree { a: Tree::new(TREE_ROWS) })),
        none),
    entry!("Data", "DataGrid", "A sheet over virtualized rows; press a cell, or use the arrows.",
        false,
        |s| on(s, Demo::DataGrid(DDataGrid {
            a: {
                let mut g = DataGrid::new(["Name", "Type", "Size", "Lines"], 200, 26.0, grid_row);
                // Sizes and line counts are numbers: their headers sit at
                // the end of the column, where `EndCell` puts them (B51).
                g.align[2] = fulgurite::style::Align::End;
                g.align[3] = fulgurite::style::Align::End;
                g
            } })),
        // The cell in a sheet's own notation: a column letter and a
        // one-based row, as the gutter numbers it.
        |s| match s.store.grid_cell {
            Some((r, c)) => format!("selected: file-{r:03}.rs, cell {}{}", (b'A' + c as u8) as char, r + 1),
            None => "selected: none".into(),
        }),
    // M84/T84.3: an animated image. `true` for "animates": its frame
    // depends on the clock, so M57's D5 parity skips it, and `advance`
    // takes it before the per-frame path -- it wakes at the GIF's own rate
    // through `wake`, not at vsync.
    entry!("Media", "Image", "A decoded GIF, played at its own frame rate; pause it.",
        true,
        |s| on(s, Demo::Image(DImage { a: spin_image(s.store.spin.frame()), pause: pause_button() })),
        |s| (if s.store.spin.playing { "playing" } else { "paused" }).into()),
    // M84/T84.8: a video. `true` for "animates", as the Image entry: its
    // picture is the feed's, so M57's D5 parity skips it; `advance` takes it
    // before the per-frame path, since its frames arrive as messages.
    entry!("Media", "Video", "The same GIF as a stream: play it, pause it, seek on the track.",
        true,
        |s| {
            show_clip_at(&mut s.store);
            on(s, Demo::Video(DVideo { a: clip_video(&s.store.clip) }))
        },
        |s| clip_status(&s.store.clip)),
];

/// **The Video demo's image id** — M84/T84.8. In the application's own store
/// (`Store::clip_images`, through `App::images`), not the program's: a feed
/// replaces its pixels per frame, which the window-side store, read once,
/// cannot take.
pub const CLIP: fulgurite::display::ImageId = fulgurite::display::ImageId(2);

/// The Video demo's subscription kind: `jobs` answers `video_job` for it.
pub const CLIP_KIND: u64 = 84;

/// **The Video demo's sources** — one, the committed GIF, as a stream. A
/// `GifFeed` opens it by index from its subscription key, on the worker.
pub struct Clips;

impl fulgurite_shell::video::GifLibrary for Clips {
    fn gif(index: u16) -> Option<&'static fulgurite_shell::image::DecodedImage> {
        (index == 0).then(spin)
    }
}

/// The Video demo's feed: the GIF as a stream.
pub type ClipFeed = fulgurite_shell::video::GifFeed<Clips>;

/// What the Video demo shows — every field of it the application's, written
/// by its handlers and its `apply`, and copied onto the widget by `refresh`.
#[derive(Default)]
pub struct Clip {
    pub playing: bool,
    pub position_ms: u32,
    pub duration_ms: u32,
    /// What `ImageStore::replace` answered for the frame on show.
    pub frame: u32,
    /// The source picture on show (the GIF's frame index).
    pub index: u32,
    /// Bumped per seek, so each seek is a new subscription key.
    pub seek: u16,
    /// The key the running feed was declared under.
    pub key: u64,
    /// The last fraction `on_seek` was handed.
    pub last_seek: Option<f32>,
    /// Frames applied from a key that is not the one declared: a feed the
    /// host stopped whose frames still landed. T84.7's stop keeps it 0, and
    /// the drive's scrub reads it.
    pub stale: u32,
}

impl Clip {
    fn key(&self) -> u64 {
        fulgurite_shell::video::VideoKey { source: 0, seek: self.seek, start_ms: self.position_ms }.pack()
    }
}

fn clip_status(c: &Clip) -> String {
    let seek = match c.last_seek {
        Some(f) => format!("{f:.3}"),
        None => "-".into(),
    };
    format!(
        "{}, {} / {} ms, frame {}, seek {seek}, stale {}",
        if c.playing { "playing" } else { "paused" },
        c.position_ms,
        c.duration_ms,
        c.index,
        c.stale
    )
}

/// The Video demo's widget, wired to the store.
fn clip_video(c: &Clip) -> Video<Store> {
    let g = spin();
    let mut v = Video::<Store>::new(CLIP, fulgurite::desc::Size { w: g.w as f32, h: g.h as f32 });
    v.play.on_click = Some(toggle_clip);
    v.on_seek = Some(seek_clip);
    v.set_label("A ring of four segments, one lit, turning");
    v.picture.set_alt("A ring of four segments, one lit, turning");
    v.playing = c.playing;
    v.position_ms = c.position_ms;
    v.duration_ms = c.duration_ms;
    v.frame = c.frame;
    v
}

/// Show the picture at the store's position now, from the feed's first
/// frame there — a paused seek must show where it went, and no
/// subscription runs while paused. On the frame thread, but only on a seek
/// or a seed, never per video frame.
pub fn show_clip_at(s: &mut Store) {
    use fulgurite_shell::video::VideoFeed;
    let Some(mut feed) = ClipFeed::open(s.clip.key()) else { return };
    s.clip.duration_ms = feed.duration_ms();
    if let Some(f) = feed.next_frame() {
        if let Some(n) = s.clip_images.replace(CLIP, f.w, f.h, &f.rgba) {
            s.clip.frame = n;
            s.clip.index = f.index;
            s.clip.position_ms = f.position_ms;
        }
    }
}

/// Run the feed from the store's position, under a new key: declaring it
/// is all a handler can do (the host starts it), and a key the host is
/// already running would start nothing.
fn declare_clip(s: &mut Store) {
    s.subs.clear();
    s.clip.key = s.clip.key();
    s.subs.declare(CLIP_KIND, s.clip.key);
}

/// The play button. **Flips** `playing`: a play declares the feed, a pause
/// un-declares it, and the host stops the job (M84/T84.7).
fn toggle_clip(s: &mut Store, _: &EventCtx) {
    s.clip.playing = !s.clip.playing;
    if s.clip.playing {
        s.clip.seek = s.clip.seek.wrapping_add(1);
        declare_clip(s);
    } else {
        s.subs.clear();
    }
}

/// A seek: the fraction the widget computed, times the store's own
/// duration. Shows the frame there at once, and re-keys a running feed.
fn seek_clip(s: &mut Store, cx: &EventCtx) {
    let Some(f) = fulgurite_widgets::seek_fraction(cx) else { return };
    s.clip.last_seek = Some(f);
    let d = s.clip.duration_ms;
    s.clip.position_ms = ((f * d as f32).round() as u32).min(d.saturating_sub(1));
    s.clip.seek = s.clip.seek.wrapping_add(1);
    show_clip_at(s);
    if s.clip.playing {
        declare_clip(s);
    }
}

/// **A frame the feed sent**, applied — the application's `apply`
/// (`#[app(msg = VideoFrame, apply = ..)]`). The pixels go into the store's
/// reused buffer (`ImageStore::replace`), and its answer is the frame the
/// widget paints next.
pub fn apply_clip(s: &mut Store, f: fulgurite_shell::video::VideoFrame) -> bool {
    if f.key != s.clip.key {
        s.clip.stale += 1;
    }
    match s.clip_images.replace(CLIP, f.w, f.h, &f.rgba) {
        Some(n) => {
            s.clip.frame = n;
            s.clip.index = f.index;
            s.clip.position_ms = f.position_ms;
            s.clip.duration_ms = f.duration_ms;
            true
        }
        None => false,
    }
}

/// The jobs this application's subscriptions run (`#[app(jobs = ..)]`).
pub fn clip_jobs(
    d: fulgurite::deferred::Descriptor,
) -> Option<fulgurite::spawn::JobFn<fulgurite_shell::video::VideoFrame>> {
    match d.kind {
        CLIP_KIND => Some(fulgurite_shell::video::video_job::<ClipFeed, fulgurite_shell::video::VideoFrame, fulgurite_shell::video::SystemClock>),
        _ => None,
    }
}

/// **The showcase's image id** — M84/T84.3: the committed GIF
/// (`examples/showcase/assets/spin.gif`, four 96 px frames at 100 ms),
/// decoded once and registered with `Program::images` under this id.
/// M87/T87.4's Markdown image names it too (`docs/plan-markdown.md`).
pub const SPIN: fulgurite::display::ImageId = fulgurite::display::ImageId(1);

/// The GIF's bytes, in the binary: a showcase that opens on its Image entry
/// needs no file beside it.
const SPIN_GIF: &[u8] = include_bytes!("../assets/spin.gif");

/// What the showcase lets the GIF's decode hold — M92/T92.71: the limit is
/// the application's. Four 96 px frames and the canvas are 184,320 B; a
/// MiB is room to spare without letting a replaced asset take the heap.
const SPIN_LIMIT: usize = 1 << 20;

/// The decoded GIF, once: `program()` registers its frames and `build()`
/// reads its delays for the `Playback` (M84/T84.3).
pub fn spin() -> &'static fulgurite_shell::image::DecodedImage {
    static ONCE: std::sync::OnceLock<fulgurite_shell::image::DecodedImage> = std::sync::OnceLock::new();
    ONCE.get_or_init(|| fulgurite_shell::image::decode_gif(SPIN_GIF, SPIN_LIMIT).expect("assets/spin.gif decodes"))
}

/// The program's image store: [`SPIN`]'s frames. The window reads it once
/// (`Program::images`); the headless frames (`--shot`, `--demo`, the tests)
/// hand a copy to their canvas, so they draw what the window draws.
pub fn images() -> fulgurite_shell::image::ImageStore {
    let mut store = fulgurite_shell::image::ImageStore::new();
    // A first insert answers frame 0, which `spin_image` paints from.
    let at = store.insert_decoded(SPIN, spin().clone());
    debug_assert_eq!(at, Some(0), "the decoded GIF is refused by the store");
    store
}

/// The Image demo's picture at `frame`, at the GIF's own size, named for a
/// screen reader.
fn spin_image(frame: u32) -> Image {
    let g = spin();
    let mut img = Image::new(SPIN, fulgurite::desc::Size { w: g.w as f32, h: g.h as f32 });
    img.frame = frame;
    img.set_alt("A ring of four segments, one lit, turning");
    img
}

/// The Image demo's pause button. **It flips** the store's `playing`: a
/// second press resumes. `refresh` keeps its label in step.
fn pause_button() -> Button<Store> {
    let mut b = Button::<Store>::default();
    b.label = "Pause";
    b.on_click = Some(toggle_spin);
    b
}

fn toggle_spin(s: &mut Store, _: &EventCtx) {
    s.spin.playing = !s.spin.playing;
}

/// The series the charts share, so the three demos are comparable.
pub static SAMPLE: &[f32] = &[3.0, 7.0, 4.0, 9.0, 6.0, 8.0, 5.0, 10.0, 7.5, 4.5];
/// One per sample, under its bar or point (M57/B30).
pub static SAMPLE_LABELS: &[&str] = &["J", "F", "M", "A", "M", "J", "J", "A", "S", "O"];
