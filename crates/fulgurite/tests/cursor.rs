//! T14.6: the pointer shape as a style property.

use fulgurite::style::{Cursor, Patch, Rule, Selector, Stylesheet};
use fulgurite::{pass, Style};

/// **The budget this design was gated on.** `Style` is resolved per
/// node, so a byte here is a byte times every node of every tree —
/// which is why the cursor is a `Style` field and not a `NodeState`
/// one, and why this assertion exists rather than a comment saying it
/// was free once.
///
/// **M86/T86.1 took byte 82** (`transition`, tens of ms) and `Style`
/// stayed 84; its level, `NodeState::paint_mix`, found `NodeState`
/// full (84/84) and grew it to **88** — 172 B per node, K86d's maximum
/// (`docs/results-transitions.md`). `Cmd` and `Event` are not per node
/// and are asserted unchanged below.
///
/// **84 since M82/T82.3**: `background_fill`, the fill table index, found
/// no spare byte (M80 took the last two) and grew the tail slot by four;
/// 81 of 84 bytes are used, and the mirror below prints both.
///
/// **80 since M27/T27.1, and re-budgeted rather than edited.** The
/// cursor really was free: at 72 B it fit the tail padding beside
/// `align`, `focus_ring` and `visible`. That slot is now *exactly* full
/// — four `u8`s in four bytes, zero spare — so the border's
/// `border_width: u8` could not fit and cost four bytes, and
/// `border_color: Color` four more. This comment's predecessor said a
/// field "either fits or gets re-budgeted rather than paid for
/// silently"; the measurement that discharges that is in
/// `docs/results-embedded.md` — **`.text` +328 B, `.rodata` +4 B on
/// `thumbv7em-none-eabihf`, and per-node RAM 148 B → 156 B**.
///
/// The alternative was to move `align` out, since only containers read
/// it — that frees one byte of the slot and would have made
/// `border_width` free. It was declined: `i18n::mirror_styles` rewrites
/// `align` in one flat pass over the style array, and per-widget
/// alignment turns RTL mirroring into a tree walk through a trait method
/// every custom container must remember to implement.
/// `docs/plan-widget-parity.md` T27.1 has the argument.
#[test]
fn the_cursor_costs_nothing() {
    // M80/T80.2-T80.3 took both spare tail bytes of `Style` and one of
    // `NodeState`; **M82/T82.3's `background_fill` grew `Style` 80 -> 84**
    // and took `NodeState`'s last spare byte (84/84) —
    // `docs/plan-iced-roadmap.md` §2.1, `docs/results-embedded.md`.
    // **M86/T86.1**: `transition` takes `Style`'s byte 82 (still 84), and
    // `paint_mix` grows `NodeState` 84 -> 88 (parent: 84 / 84,
    // 168 B/node, 16.4 KB per 100 nodes).
    // **M63/T63.1**: `limits` (12 B: four `u16` limits, a two-byte ratio
    // and the one-byte mask that makes `Limits::is_none` a single compare,
    // plus `Limits`' own pad byte) grows `Style` 84 -> 96, 94 of it used,
    // under K63.1 below. The mask is the byte that took 92 to 96: a 93rd
    // byte pads to the next four (`docs/plan-style-capabilities.md` T63.1).
    // **M63/T63.2**: `margin` (4 B, whole px per side, and no mask byte:
    // `Margin::is_none` is one four-byte compare) grows `Style` 96 -> 100,
    // 98 of it used.
    // **M63/T63.6**: the shadow's colour (4 B) and offset (2 B, an `i8`
    // per axis) grow `Style` 100 -> 104, 104 used, and `NodeState`'s copy
    // 88 -> 96, 94 used: 200 B/node.
    // **M63/T63.3**: the alignment is a byte of `Style::text_flow` where
    // `rich-style` is (this host, through `std`), growing `Style` 104 -> 108,
    // 105 used; a firmware stores none and stays 104 (`fixtures/embedded`).
    // Its `NodeState` copy takes one of the two spare bytes (96, 95 used):
    // 204 B/node here.
    // **M63/T63.4**: the opacity is a byte of `Style` where `rich-style` is
    // (`style::Opacity`, a ZST elsewhere), `Style` 108 with 106 used, and its
    // `NodeState` copy is bits 16-23 of `paint_mix`: no struct grows, and
    // `NodeState`'s last spare byte stays spare (`docs/plan-style-capabilities.md`
    // T63.4's design record measured filling it at +1.5-1.7% of `crossover`).
    // **M64/T64.9**: `docs/plan-lss-parity.md` §2.2's bytes A and B
    // (`style::Arrange`, `style::LineGap`) fill `Style`'s two spare tail
    // bytes where `rich-style` is: 108 B with 108 used, and nothing grows.
    let (style, state) = (core::mem::size_of::<Style>(), core::mem::size_of::<fulgurite::NodeState>());
    let (style_used, state_used) = (style_used_bytes(), state_used_bytes());
    println!(
        "Style {style} B (bound 108; {style_used} B used, bound 108), NodeState {state} B (bound 96; {state_used} B used, bound 95): {} B/node (bound 204), {:.1} KB per 100 nodes (bound 24 KB)",
        style + state,
        (style + state) as f32 * 100.0 / 1024.0
    );
    assert_eq!(core::mem::size_of::<Style>(), 108, "Style grew; every node grew with it");
    assert_eq!(core::mem::size_of::<fulgurite::NodeState>(), 96);
    // K1: neither is per node, and M86 moves neither.
    let (cmd, event) = (core::mem::size_of::<fulgurite::Cmd>(), core::mem::size_of::<fulgurite::Event>());
    println!("Cmd {cmd} B (bound 60), Event {event} B (bound 16)");
    assert_eq!(cmd, 60, "Cmd changed");
    assert_eq!(event, 16, "Event changed");
    // **The used-bytes mirrors** (the `glass_cmd.rs` payload pattern):
    // `size_of` alone cannot see a byte that lands in padding — a second
    // `u8` beside `background_fill` still pads to 84 — so the fields are
    // summed too. The destructuring names every field, so a new one is a
    // compile error here before it is a number.
    assert_eq!(style_used, 108, "Style's fields grew into its padding; that is a byte every node pays for");
    // 88 before M63/T63.6: `paint_mix` is a `u32` so the struct had no
    // padding (see its rustdoc; a `u16` would read 86 here and cost the
    // firmware 142 B). 94 since, two bytes of tail padding left; 95 since
    // M63/T63.3, one left.
    assert_eq!(state_used, 95, "NodeState's fields changed");
    assert_eq!(core::mem::size_of::<Cursor>(), 1);
}

/// **`Length` is 8 B** — M85/T85.0 (`docs/plan-layout-input.md`). `Style`
/// holds two of them, so a variant wider than `Fixed(f32)` would grow every
/// node by 16 B; the flexible length T85.1 adds is decided on the claim
/// that it does not, and this is where that claim can fail.
#[test]
fn a_length_is_eight_bytes() {
    let l = core::mem::size_of::<fulgurite::style::Length>();
    println!("Length {l} B (bound 8), Style {} B", core::mem::size_of::<Style>());
    assert_eq!(l, 8, "Length grew; Style carries two of them");
}

/// **K63.1, M63's whole budget** (`docs/plan-style-capabilities.md` §0
/// and §8.2 items 4–9): over the milestone `Style` grows by at most
/// 24 B per node, from the 84 B it had when M63 started (`69e85811`).
///
/// The exact asserts above still hold every byte, so each M63 task that
/// grows a struct edits them and prints its size; this bound is the one
/// they cannot creep past one task at a time. **The owner's answers of
/// 2026-11-24** (§8.6 Q2, Q3) bound the other two, asserted here since
/// M63/T63.1: `NodeState` at most 96 B (8 over its base), and `Patch` at
/// most 168 B on a 64-bit host (40 over), where it is measured; the RAM per
/// 100 nodes is printed against the 24 KB row the exact asserts and
/// `fixtures/embedded` hold.
#[test]
fn k63_1_style_grows_at_most_24_bytes_over_m63() {
    const BASE_STYLE: usize = 84;
    const BASE_STATE: usize = 88;
    const BASE_PATCH_64: usize = 128;
    const K63_1: usize = 24;
    const Q2_STATE: usize = 8;
    const Q3_PATCH_64: usize = 40;
    let (style, state, patch) =
        (core::mem::size_of::<Style>(), core::mem::size_of::<fulgurite::NodeState>(), core::mem::size_of::<Patch>());
    println!(
        "K63.1: Style {style} B, {:+} over M63's base of {BASE_STYLE} (bound +{K63_1}); \
         NodeState {state} B, {:+} over {BASE_STATE} (bound +{Q2_STATE}); \
         Patch {patch} B{} (bound +{Q3_PATCH_64} on a 64-bit host); {:.1} KB per 100 nodes (bound 24 KB)",
        style as isize - BASE_STYLE as isize,
        state as isize - BASE_STATE as isize,
        if cfg!(target_pointer_width = "64") {
            format!(", {:+} over {BASE_PATCH_64}", patch as isize - BASE_PATCH_64 as isize)
        } else {
            String::new()
        },
        (style + state) as f32 * 100.0 / 1024.0
    );
    assert!(
        style <= BASE_STYLE + K63_1,
        "K63.1 fired: Style is {style} B, {} B over M63's base of {BASE_STYLE}, bound {K63_1} -- \
         take the fallback (docs/plan-style-capabilities.md §0, §8.2 item 8)",
        style - BASE_STYLE
    );
    assert!(
        state <= BASE_STATE + Q2_STATE,
        "Q2 fired: NodeState is {state} B, bound {} B (docs/plan-style-capabilities.md §8.6)",
        BASE_STATE + Q2_STATE
    );
    if cfg!(target_pointer_width = "64") {
        assert!(
            patch <= BASE_PATCH_64 + Q3_PATCH_64,
            "Q3 fired: Patch is {patch} B, bound {} B (docs/plan-style-capabilities.md §8.6)",
            BASE_PATCH_64 + Q3_PATCH_64
        );
    }
}

/// **K64.1, M64's sizes** (`docs/plan-lss-parity.md` §5, Q3 answered
/// (a) on 2026-11-28): M63's bounds hold over M64. `Style` at most 108 B
/// where `rich-style` is (a host) and 104 B where it is not (a firmware,
/// whose own assert is `fixtures/embedded`'s); `NodeState` at most 96 B;
/// `Patch` at most 140 B on a 64-bit host: 168 until T64.1 gave 28 B
/// back by moving eight `Option<f32>`s into `Scalars`, and lowered to what
/// it measured (`docs/results-lss-parity.md` §6). Every figure is printed beside its bound and its used bytes,
/// so a task that spends one of `Style`'s two host tail bytes (§2.2's
/// byte A and byte B) shows it here before it shows anywhere else. A
/// task that needs more stops and asks the owner with the figure and the
/// RAM per 100 nodes against 24 KB.
#[test]
fn k64_1_m64_keeps_m63s_struct_bounds() {
    let rich = fulgurite::ops::HONOURS_LIMITS;
    let style_bound: usize = if rich { 108 } else { 104 };
    const STATE_BOUND: usize = 96;
    const PATCH_BOUND_64: usize = 140;
    let (style, state, patch) =
        (core::mem::size_of::<Style>(), core::mem::size_of::<fulgurite::NodeState>(), core::mem::size_of::<Patch>());
    println!(
        "K64.1: Style {style} B ({} used; bound {style_bound}, {}); NodeState {state} B ({} used; bound {STATE_BOUND}); \
         Patch {patch} B (bound {PATCH_BOUND_64} on a 64-bit host); {:.1} KB per 100 nodes (bound 24 KB)",
        style_used_bytes(),
        if rich { "rich-style, a host" } else { "no rich-style, a firmware's" },
        state_used_bytes(),
        (style + state) as f32 * 100.0 / 1024.0
    );
    assert!(style <= style_bound, "K64.1 fired: Style is {style} B, bound {style_bound} -- ask the owner (docs/plan-lss-parity.md Q3)");
    assert!(state <= STATE_BOUND, "K64.1 fired: NodeState is {state} B, bound {STATE_BOUND} -- ask the owner (Q3)");
    if cfg!(target_pointer_width = "64") {
        assert!(patch <= PATCH_BOUND_64, "K64.1 fired: Patch is {patch} B, bound {PATCH_BOUND_64} (Q3, T64.1)");
    }
}

/// The sum of `Style`'s field sizes, without padding — M82/T82.3.
fn style_used_bytes() -> usize {
    use core::mem::size_of_val as z;
    let Style {
        width,
        height,
        padding,
        limits,
        spacing,
        color,
        background,
        radius,
        font_size,
        font_weight,
        shadow,
        shadow_color,
        shadow_offset,
        pressed_dim,
        hover_dim,
        align,
        focus_ring,
        cursor,
        border_width,
        border_color,
        line_height,
        text_flow,
        background_fill,
        transition,
        opacity,
        arrange,
        line_gap,
        visible,
        disabled,
        margin,
    } = Style::default();
    z(&width)
        + z(&height)
        + z(&padding)
        + z(&limits)
        + z(&spacing)
        + z(&color)
        + z(&background)
        + z(&radius)
        + z(&font_size)
        + z(&font_weight)
        + z(&shadow)
        + z(&shadow_color)
        + z(&shadow_offset)
        + z(&pressed_dim)
        + z(&hover_dim)
        + z(&align)
        + z(&focus_ring)
        + z(&cursor)
        + z(&border_width)
        + z(&border_color)
        + z(&line_height)
        + z(&text_flow)
        + z(&background_fill)
        + z(&transition)
        + z(&opacity)
        + z(&arrange)
        + z(&line_gap)
        + z(&visible)
        + z(&disabled)
        + z(&margin)
}

/// The same for `NodeState`.
fn state_used_bytes() -> usize {
    use core::mem::size_of_val as z;
    let fulgurite::NodeState {
        constraints,
        size,
        pos,
        fg,
        bg,
        radius,
        font_size,
        font_weight,
        shadow,
        shadow_color,
        shadow_offset,
        pad,
        pressed,
        hovered,
        focused,
        focus_ring,
        border_color,
        border_width,
        disabled,
        line_height,
        text_align,
        fill,
        paint_mix,
    } = fulgurite::NodeState::default();
    z(&constraints)
        + z(&size)
        + z(&pos)
        + z(&fg)
        + z(&bg)
        + z(&radius)
        + z(&font_size)
        + z(&font_weight)
        + z(&shadow)
        + z(&shadow_color)
        + z(&shadow_offset)
        + z(&pad)
        + z(&pressed)
        + z(&hovered)
        + z(&focused)
        + z(&focus_ring)
        + z(&border_color)
        + z(&border_width)
        + z(&disabled)
        + z(&line_height)
        + z(&text_align)
        + z(&fill)
        + z(&paint_mix)
}

#[test]
fn the_default_is_the_default_cursor() {
    assert_eq!(Style::default().cursor, Cursor::Default);
}

#[test]
fn a_stylesheet_rule_sets_it() {
    use fulgurite_widgets::ops::Label;
    use fulgurite::{StaticTree, Widget};

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct Ui {
        #[widget_id("grabbable")]
        a: Label,
        b: Label,
    }

    let ui = Ui::default();
    let mut styles = pass::default_styles(&ui);
    let sheet = [Rule::new(Selector::Id("grabbable"), Patch::new().cursor(Cursor::Grab))];
    fulgurite::style::cascade_deep(&mut Ui::default(), Stylesheet::new(&sheet), &mut styles);

    assert_eq!(styles[1].cursor, Cursor::Grab, "the rule reached it");
    assert_eq!(styles[2].cursor, Cursor::Default, "and nothing else");
    let _ = <Ui as Widget>::NODE_COUNT;
}

/// Widgets carry the shape their kind implies, so an application does
/// not write a rule to get an I-beam over a text field.
#[test]
fn the_widgets_that_should_have_one_do() {
    use fulgurite_widgets::ops::Button;
    use fulgurite::widget::Node;
    use fulgurite_widgets::{TextArea, TextInput};

    struct S;
    let field: TextInput = TextInput::default();
    let area: TextArea = TextArea::default();
    let button: Button<S> = Button::default();

    assert_eq!(field.defaults().cursor, Cursor::Text);
    assert_eq!(area.defaults().cursor, Cursor::Text);
    assert_eq!(button.defaults().cursor, Cursor::Pointer);
}
