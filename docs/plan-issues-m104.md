# M104: the GitHub issues, fixed or built

> Written 2026-12-21 from `docs/results-issues-2026-12-20.md`, which
> probed issues #1 to #11 on `aleanon/Fulgurite` at `b4387b48`, and from
> issue #12, filed after it and added on the owner's word the same day. The owner
> asked for every issue to be fixed or built **except #2** (per-side
> border widths, deferred by `docs/plan-lss-parity.md` Q3; it reopens
> only on that ruling). Nothing is posted on GitHub without the owner's
> word. **Base: `9b2a9190`** (K2's milestone base, M95/T95.12).

## 1. The protocol every task follows

M100's protocol (`docs/plan-review-fixes-fc924cb5.md` §1), shortened:

- **Red before green.** Each defect is shown red by a test or gate first,
  and the commit body names the injection that turns the gate red again
  and by how much. A feature's test is shown red against the base before
  the feature lands.
- **The sibling sweep.** A fix names every other member of its family
  and either fixes it or says why it is not a member; where the family is
  enumerable, the gate enumerates it.
- **Docs in the same commit**: the rustdoc, the book's attribute table
  where a derive key changes, and `docs/00-handoff-static-tree.md` where a
  design question settles.
- **Firmware and stack.** A task that changes derive-emitted code or a
  widget firmware links runs `just firmware-delta <parent>` (K4: 550 B a
  task on `firmware_interactive`) and `just stack`, and prints both in its
  commit body.
- Task ids go in commit subjects, and each commit names its issue
  (`#6`, not a link).

## 2. The tasks

| task | issue | what | kind |
|---|---|---|---|
| T104.0 | #6, #7, #10 | an absent child (`Option::None`, a closed `Veil`) takes no fill share and no gap | defect, S2 |
| T104.1 | #9 | a `ScrollView` with a shrink or fill main axis sizes to its content, clamped to the offer | defect, S2 |
| T104.2 | #5 | Escape skips a window-anchored passive toast while anything else is open | defect, S3 |
| T104.3 | #1 | `Button` reads `text-align` as `Label` does, behind `rich-style` | feature, S3 |
| T104.4 | #3 | `CheckBox` and `Radio` paint the border their style names, in their own shape | feature, S3 |
| T104.5 | #4 | `ScrollView`'s 256-node cap raised to 1,024, with the fitted ladder | limit, S3 |
| T104.6 | #8 | run-time classes on a derived container, and per-row classes in a `Repeat` | feature, S3 |
| T104.7 | #11 | `#[derive(App)]` takes `clip_for`, `answered` and `failed` | feature, S3 |
| T104.8 | #12 | a masked (password) mode on `TextInput`, with a reveal flag | feature, S3 |
| T104.9 | #13 | an application's zoom: `Program::scale_factor`, a function of the state (after the close) | feature, S3 |
| T104.10 | #17 | a placeholder built at run time, `TextInput::set_placeholder_str`; `Labelled<W, T>` | feature, S3 |
| T104.11 | #16 | the window's logical size reaches the application, `Program::on_resize` | feature, S3 |
| T104.12 | #14 | an open popup in a `List` row the surface does not show is still deferred, drawn and hit | defect, S2 |
| T104.13 | #15 | a cross-`Fill` child of a `Shrink` container counts at its natural size and is laid out at the settled extent | defect, S2 |
| T104.14 | #18 | a run that fits on one line measures at its unrounded pen, and the painter does not wrap it (reverses Q9 (c) for one-line runs) | defect, S2 |
| T104.15 | #19 | a spoken name built at run time: every `set_label` takes a `String` as well as a `&'static str` | feature, S3 |
| T104.16 | #20 | `Popup::fit`: content limited to the room on its anchor's side | feature, S3 |
| T104.17 | #21 | an application's job marked long runs on a thread of its own, `App::long_job` | feature, S3 |
| T104.18 | #22 | `Popup::group`: a press on another member's opener closes the open one and reaches the opener | feature, S3 |
| T104.19 | #24 | Alt or Super with Left or Right is the program's from any focus, outside macOS (`Key::to_app`) | defect, S3 |
| T104.20 | #23 | the mouse's back and forward buttons, and the browser keys, post `Event::Navigate` to `Program::on_navigate` | feature, S3 |

### T104.0 (#6, #7, #10)

`ops::takes_space` reads only the cascaded `visible` flag; an `Option`
that is `None` and a closed `Veil` hide themselves inside their own
layout, after their parent has counted them. **The fix is a presence
query on the node that the parent asks before it counts a child**, which
`Option` and `Veil` answer and every wrapper forwards. A wrapper that
forgets to forward is the shape `Deferring` had (AGENT.md: a provided
method is wrong for a wrapper), so the query is either required or held
by the wrapper contract (`crates/fulgurite-shell/tests/wrapper_contract.rs`,
whose family `tools/source-index`'s containers scan enumerates); the task decides which by what it
costs, and says so. Gates: the three measurements in the results doc as
tests (a `None` fill sibling: 200 px → 400 px; a closed modal: 375 px
short → full height; two `None` children in a spaced row: 32 px of gaps
→ 0), and a shadow-oracle case that toggles a `None` under
`Boundaries` and checks the parent re-lays.

**Built (2026-12-21).** `Node::in_flow`, **provided** (`true`), asked by
every counting site of the derive through `ops::occupies`; answered by
`Option` and `Either` (forwarded), `Veil` (`open`), `Toast` (not hidden),
`Popup` (never: its box is zero open or closed), and forwarded by
`Tooltip` and `ContextMenu`. Required would have been a line in each of 97
`impl Node`s, 90 of them `true`; the forwarding is held instead by
`wrapper_contract.rs`'s presence case, which puts `None` in every slot of
every `forwards:` wrapper under a padded fixed-box sheet and asks that a
wrapper left with no area answer `false` and one with an area `true`. It
found `Tooltip` and `ContextMenu` answering `true` over a 0 × 0 box. A
derived enum is not a forwarder: it resolves a box of its own (`Fill`
across). `tests/absent_child.rs`: 200 → 400 px, 400 px short → 800 (this
setup's modal; the results doc's 375 was another window's), 32 → 0 px of
gaps. The shadow case (`shadow.rs`) toggles a bound `None` four times:
the fill below reads 200, 97, 200, 97, 200 px, compared and quiet.
Out-of-flow children are also no longer cross-stretched in `place` (a
`None` reported a 400 × 0 box). Taking a `Popup`'s gap away shortened the
event matrix's page by one gap, which put a `reach` press on the page
scroller's track: `scrollview` is exempted there, with its reason.

### T104.1 (#9)

Measure the content before resolving the scroller's own box when its
main axis is shrink or fill, and clamp to the offer. The `IS_RIGID`
claim changes with it, and its doc. Gate: a shrink `ScrollView` over
90 px of content lays out at 90 px (0 at the base), and one over more
content than the offer lays out at the offer and scrolls.

**Built (2026-12-21).** "Shrink or fill" is read as the results doc
wrote it, shrink or **flexible**: a `Fill` axis under a bounded offer is
the offer whatever the content, and making it content-sized would shrink
every default scroller over short content. A content-sized axis is given
the offer as its `Fill` span, and the box is resolved again from the
content, clamped to the offer. `tests/scroll_shrink.rs`: 0 → 90 px over
90 px; over 450 px in a 200 px window, 0 → 200 px, and a wheel moves the
offset 0 → 60 of 250. `IS_RIGID` is `false` now (a sheet decides it, a
type cannot). It also gives R-g-close-32's strip the height it lacked:
`height: Shrink` on a strip in an overflowing page reads 40 px, its
content (`fulgurite-agent/tests/lint.rs`, case 4).

### T104.2 (#5)

Escape closes the last overlay in paint order (M96/T96.0, WCAG 1.4.13).
A window-anchored passive toast is neither hover nor focus content and
already opts out of outside-press dismissal; Escape skips it while any
other overlay is open, and still closes it when it is alone. Gate: both
directions in one test, and the event matrix's Escape column.

**Built (2026-12-21).** `pass::escape_target`: the topmost entry that is
not passive and window-anchored, else the topmost. The case is in
`crates/fulgurite-shell/tests/overlay_passive_tip.rs` (#5's tree: a menu,
then a toast declared after it), under both strategies, a `site:
escape_target` marker for the overlay-readers scan. At the base the first
Escape closed the toast and left the menu open. The matrix holds no
Escape column: its trap excuses Escape as "leaving the modal", and the
excuse now points at this case. The family is one widget: a `Popup` that
is `passive` with `Anchor::WindowBottom` (the only anchor whose
`dismissed_by_outside_press` is false; a `Veil` is modal). Host-only.

### T104.3 (#1) and T104.4 (#3)

`Button::paint` reads the alignment `Label` reads, behind the same
`rich-style` gate, so firmware folds it away and the default output is
byte-identical. `Toggle`'s seed gains `BORDER`, and each shape strokes
with its own radius (`ops::border` would draw a square ring around a
round radio). Gates: a left-aligned button's ink starts at its padding;
a bordered checkbox and radio ink their ring, and an unbordered one is
byte-identical to the base. #1's slots (icon, chevron, shortcut chip)
are a separate feature, not built here.

**Built (T104.3):** `Button` (and its menu row) declares `TEXT_ALIGN`
where the build keeps one, and its type default is `center`, so an
unstyled button paints the commands it did. `start` and `end` hand the
label to `Painter::text_run` in the content box with the alignment, as a
`Label`'s run is placed. Gate: `crates/fulgurite-shell/tests/text_align.rs`
`a_button_places_its_label_by_text_align`, at scales 1 and 2: `start`'s ink
0 px from the content box's left, `end`'s 0 px from its right, an unstyled
button's ink centre 1.5 px from the box's (bound 2); red at the base, "ink
starts at 78, the content box at 14". `style_reads`' alignment probe is
`end` now, since `center` is a button's default. Firmware +0 B on all
seven binaries; `just stack` cold frame 1,328 B of 4,096.

**Built (T104.4):** `CheckBox`, `Radio` and `Switch` declare `BORDER` and
paint body and ring through one out-of-line helper (`toggle::body`), the
ring at the body's radius, over the body and under the mark. The switch is
in the family (one type, three shapes) and strokes a pill. Gate:
`crates/fulgurite/tests/toggle_border.rs`, every shape on and off: one ring
at the shape's radius (12 for a radio and a switch whose style radius is
3), after the body, and every other command equal to the unbordered
toggle's; red at the base. Firmware +136 B on `firmware_interactive`
(bound 550), +86 to +100 on the other toggle firmwares, `firmware_data`
+0; the stack driver's, band's and partial update's folds are the base's,
so an unbordered toggle draws the same pixels on the target. Toggles read
no fill, so the book's "every bordered kind paints a fill" now says
"through `ops::border`".

### T104.5 (#4)

Raise `MAX_SCROLL_NODES` and `MAX_FITTED_NODES` to 1,024 and extend the
fitted ladder. **Kill rule K104.5:** M61's K2 (warm build under 100 ms
of the `.lss` checks) and the showcase's warm build within 5% of the
base; firmware +0 B. If it fires, the cap stays and the limit is
documented in the rustdoc and the book with the figure. The seven other
wrappers with the same cap are listed and raised with it or named with
the reason they stay.

**Built (2026-12-21); K104.5 holds.** All nine bounds are 1,024:
`MAX_SCROLL_NODES`, `MAX_FITTED_NODES` (the ladder gains 320, 384, 448,
512, 640, 768, 896 and 1,024, each step a quarter or less), and the seven
siblings, `MAX_GLASS_NODES`, `MAX_VEIL_NODES`, `MAX_POPUP_NODES`,
`MAX_CONTEXT_NODES`, `MAX_SPLIT_NODES`, `MAX_PULL_NODES` and
`MAX_SURFACE_NODES` (`Card`, `Pin`, `Pop`, `Tooltip`). None stays: each
is a compile-time array whose published table is fitted, so the bound
costs no bytes. Not raised, not named by the issue: `Either` and
`Labelled` (64), `AppBar` (64) and the choosers' and pickers' part tables
(8), which hold a fixed shape, not a page.
`crates/fulgurite-shell/tests/big_wrappers.rs` puts a 335-node page in
each and in a generic derived container; at the base it does not build
("ScrollView content exceeds MAX_SCROLL_NODES"). The scroller lays its
last row out at index 336 and scrolls it into the viewport. K104.5,
measured: K2 holds (`just bench-lock ./scripts/lss_build_cost.sh 8`:
tally +0 ms, showcase +38 ms of 100); the showcase's warm build (`touch`,
`cargo build --tests`, user instructions counted by `perf stat`, base and
raised alternated twice, ten runs a side) reads 672.1 against 673.4 at
the base, −0.2% (the wall clock was unusable, the machine at load 20);
every firmware +0 B `.text` and `.rodata`. **The owner accepted the
instruction count in place of the wall clock (2026-12-21).** The bound
is on nodes *written* inside one wrapper (`NODE_COUNT`), not on what is
visible and not on a virtual list's length: a `Repeat` is one node of
its parent's table however many rows its data holds.

### T104.6 (#8)

A leaf already carries a run-time class (`HasClasses`, set by `#[bind]`).
Extend it to a derived container, so a rule can style its descendants,
and to a `Repeat`'s rows, so a row's class comes from its data. Firmware
+0 B on every profile (`Style` and `NodeState` do not grow: classes live
on the widget, as M64/T64.8's do). Gate: a rule `.selected > Label`
styles the label of the one row whose data says selected, under both
strategies, and a class change marks only that row.

**Built (2026-12-21).** A derived container names the field that keeps
its bits, `#[widget(classes = bits)]` (a `style::Classes`, data and not a
child), and may then declare `#[widget_class(dynamic(..))]` on itself, at
most four, the limit every node has (`NodeDesc::with_classes`). Its
`style_state` answers the bits and it implements `HasClasses`, so in the
main table the host's snapshot watches it as it watches a `Label`. As a
`Repeat`'s row template's root, the arena cascade resolves the template
once per combination of the root's dynamic classes that a rule names
(`Arena::style_for`, `(2^d - 1) * NODE_COUNT` styles, host only, counted
in `Repeat::heap_bound`), and `layout` and `place` use the style row the
row's own bits pick, so no instance carries a style. The kind is spelled
`label`: a built-in kind is lowercase, and `Label` matches nothing.
`crates/fulgurite-shell/tests/repeat_classes.rs` holds `.selected >
label` to the one selected row under both strategies, and a selection
change to damage exactly the rows whose class moved ([2], then [2, 5],
then [5]) with one range marked; a container in the main table restyles
its own subtree alone. At the base the derive refused `dynamic(..)` on a
container. With the row's style row forced to the template's, the
variants not cascaded, or an arena's root answering no class, the
selected row stayed `#111111`. **The agent's per-row audit reads the
row's own style row since M104's close**, on the owner's word
(2026-12-21): `arena::Rows` carries every style row (`styles`), and
`Node::arena_row_classes` (`observe` only; `Repeat` answers its row
root's bits) picks the one `StyleRows::for_bits` returns, so a class rule
that hides a row's node hides it from `ui.lint` too.
`crates/fulgurite-shell/tests/row_class_audit.rs` hides an unwired button
on the odd rows of four with `.hidden > button { visible: false; }` and
holds `W1014` to rows 0 and 2, then to all four with nothing hidden. With
the audit reading the shared row, or `Repeat` answering no classes, it
named rows [0, 1, 2, 3].

### T104.7 (#11)

The derive's key parser gains `clip_for`, `answered` and `failed`, each
forwarding to the `App` method of that name. std-only. The attribute
table is held equal in the rustdoc and the book
(`scripts/check_book_includes.sh`'s neighbour). Gate: a derived app's
clipboard write is accepted (refused as empty at the base), and the
derive refuses an unknown key as it does today.

**Built (2026-12-21).** `#[app(clip_for = f)]`, `answered` and `failed`,
the last two needing `msg` as `jobs` and `now` do; their parameters are
hygienic. `crates/fulgurite-shell/tests/derive_app_hooks.rs` drives all
three through a `Host`: at the base the derive refused `clip_for` as an
unknown key; with the forwarding removed, the write is taken as nothing
and refused `Empty`, the answer is counted unmodelled (1) and the failure
too (1). `check_derive_attr_cases.py` now holds every key on the
derive's needs-`msg` list to a `fail_app_<key>_without_msg` case, with
two plants. Host-only: the emitted impl gains methods only when a key
is written, so no firmware changes.

### T104.8 (#12)

`TextInput` draws one bullet (U+2022) per grapheme in place of its text
while masked, and `set_masked(bool)` flips it, which is the reveal the app
owns. Caret stops, selection and hit testing run on the masked run, so a
caret never lands inside a grapheme the bullet stands for. **What must
not leak** is the family the sweep enumerates: the painted run, copy and
cut (refused, as platform password fields refuse them), the agent's
journal and `observe` value, the platform accessibility tree (a password
role and no value), the input method's surrounding text, and drag-out.
Each is a case in one test that reads the field's secret back through
every path and finds it in none, red at the base where it is in all.
Partial masking over an app-supplied byte range (the issue's URL case) is
built if it is the same run with a range, and deferred with its reason if
it needs a second layout path. Firmware: `TextInput` is not in a firmware
profile's tree; `just firmware-delta` confirms +0 B.

**Built (T104.8):** `TextInput::set_masked`, `masked`, `set_mask_part`
and `shown`, and the constant `BULLET`, where there is an allocator
(the leaf tier has no string to hold the bullets, so it has no `set_masked`). The
field keeps one shown string, built where the run is shaped, and every
reader of its text reads that string: the shaper, the paint, `x_of`,
`offset_at`, `spans`, the word moves, the double click and the audit's
probe. Offsets map between the value and the shown run one grapheme a
bullet, so a caret stops only at grapheme boundaries of the value. The
family was read from the code, and it is the painted run, copy and cut
(one path, `Node::selection`, which answers `None` for a selection
touching the masked part), the agent (every query serialises `observe`),
and the platform tree (the same `observe`). The input method's
surrounding text and drag-out have no path: winit is handed a caret rect
and nothing else, and no widget starts a drag. `SearchField` and
`Combobox` are members, because each publishes a public `TextInput`'s
text as its own value: both publish `shown()` now. `NumberInput` keeps
its field private, and `TextArea` is a separate editor; neither is a
member. `crates/fulgurite-shell/tests/masked_input.rs` reads three
secrets back through every path, one per member, and finds them in none.
At the base it is red in 5 of its 6 tests (19 of 19 needles in the
agent's answers and the paint, 18 of 19 in the platform tree, 9 of 19 in
copy); the sixth is the unmasked control, which requires each path to
carry the secret. **One departure from this plan:** a wholly masked
field publishes its bullets as its value, not no value, so a reader and
the agent read what the eye reads, the length included. The owner kept the bullets (2026-12-21). **Partial
masking is built**, because it is the same run with a range: the range is
a function the field asks of its value at each shaping (`set_mask_part`),
not a stored range, which would show a character typed into the masked
part for the frame between the edit and the app's next update. A partly
masked field keeps the text-input role. Not built: an input-method
purpose of `Password` (winit's `set_ime_purpose`), which needs a hook
through the core, the session and the window, and an `input.fill` that
can check a masked field (its read-back sees bullets and refuses).
Firmware: every firmware +0 (`just firmware-delta 0159248f`); the mask
sits behind one boxed pointer, so the alloc-tier record's `Ui` grew 8 B
(1,448 to 1,456; inline it would have been 32 B,
`docs/results-embedded.md`, "A masked `TextInput`'s RAM").

### T104.9 (#13)

Filed after the close, and built on the owner's word (2026-12-21). A
window's scale came from the monitor alone, `fulgurite-winit`'s
`scale_of`, and from `FULGURITE_SCALE`, a test hook a release build
refuses to start with; `ScaleFactorChanged` set it again, and no
application can reach `Host::set_scale`. So no application could offer
a zoom or correct an X11 display left at `Xft.dpi` 96.

**Built:** `Program::scale_factor(fn(&A) -> f32)`, iced's
`Application::scale_factor`: the zoom is a function of the state, so a
text-size setting is a field and Ctrl+= is a message. The host keeps the
monitor's scale (`Host::set_scale`, still what the window says) and the
zoom apart, and lays out at their product (`Host::scale`;
`Host::monitor_scale` and `Host::zoom` read each), so a monitor change
keeps the zoom. The function is asked when the host is built (a
persisted zoom is in force on the first frame), after every pump, and
after `adopt`, `restore` and `reload`. A change is drawn on the frame of
the pump that made it: `Host::pump_with` pumps again at the new scale,
retention reset, and a session, whose measurer is for one scale, pumps
with `Host::pump_frame`, asks `Host::rezoom`, and lays the frame out again
with a measurer for the new scale. **Not in the core driver**: the scale
reaches it by value in `Parts`, and moving it mid-pump would have put the
change on every firmware's frame path; the re-pump costs a second pump
on a zoom change only. The window, `Program::host()` and the agent all
pump through these, so the window crate is unchanged.

**The owner's rulings (2026-12-21):** the window keeps its size, so the
content reflows (the logical viewport is the surface over the product);
a zoom that is not finite or not above zero is 1.0, and the rest is
clamped to 0.25–8 (`fulgurite_shell::zoom_of`); and the framework does
not correct X11's reported DPI itself (an application can, with this,
and winit's WINIT_X11_SCALE_FACTOR=randr is the user's lever).

`crates/fulgurite-shell/tests/zoom.rs`, six tests, each injection red on
its own: `pump_with` without its second pump (the zoom's frame drew the
button at 44 px, not 88); the scale set from the monitor alone (all six,
a monitor change replacing the zoom first); no `set_zoom_key` at build
(the boot test, scale 1 against 1.25); `reasked` without `rezoom` (the
adopt test); the session's re-pump without a new measurer (the last
measurer asked for at 1, not 2); `zoom_of` without its clamp. The agent
still reports `scale` as the product; it names no zoom (no wire change).
Firmware: the shell only, +0 B.

### T104.10 (#17)

Filed with #14–#16 after the close; evaluated 2026-12-21 at `34bfec63`
and built on the owner's word the same day, as T104.10–T104.13.
`TextInput::set_placeholder` took a `&'static str`, so a placeholder read
from data ("2 (the latest)") meant leaking a `String` on every change. The
`'static` field was kept for the RAM it saves on the target, where owned
storage (`InlineText<64>`) would cost every field about 65 B.

**Built:** `TextInput::set_placeholder_str(&str) -> bool`, `alloc` only.
It copies into the field's out-of-line slot, the box T104.8's mask lives
in (renamed `OutOfLine`), reusing its buffer, so a field that is never masked
and never given one still pays one pointer. `placeholder()` answers the
run-time text first and returns `&str` (an API break, D4). Both setters
compare by content and return whether what is shown changed, and a
`'static` placeholder set later drops the run-time one. **The sibling:**
`Labelled::label` was a public `&'static str`; `Labelled<W, T: AsRef<str>
= &'static str>` keeps every existing label as it was and takes a
`String`. Its memo already keyed on the text's content.

`tests/text_memo_keys.rs` and `tests/labelled.rs`, each injection red on
its own: the setter without its memo clear (the run-time placeholder kept
an empty field's 16 px against 128); `placeholder()` ignoring the slot
(it answered the old text); no content comparison (the same text reported
a change); the `'static` setter keeping the slot (the run-time text stayed
painted); `Labelled`'s memo keyed on `""` (a rewritten label stayed 146 px
against 167).

### T104.11 (#16)

`Host::viewport()` (the logical width and height, the scale, the scheme)
fed the `@media` queries and nothing else: no event, context or hook
carried it to the state, so a layout decision that depends on the space
(a menu that starts a new column only when the next section would run
past the bottom) had to guess a fixed budget.

**Built:** `Program::on_resize(fn(&mut State, Viewport) -> KeyOutcome)`,
shaped like `on_theme` and installed by `Program::host`
(`Host::set_on_resize`). `Host::pump_frame` tells the hook the viewport
at the start of the pump, before dispatch, when it differs from the one
last told: so on the first pump, after a resize, a monitor change, a zoom
(the window keeps its size, so a zoom changes the logical size), or a
change of scheme. What the hook writes is in the state that pump's
`App::update_marked` and after-update keys read, so a sheet, a page or a
zoom keyed on it is on that pump's frame. `Handled` marks the tree; a
size or a scale has already reset retention. **Told once per change**:
a hook that zooms from the size is told the size the zoom gives in the
same pump (`Host::pump_with`'s second pump) and not asked again, so it
cannot loop within a pump. `adopt`, `restore` and `reload` forget what
was told, so the installed state is told at the next pump.

**Not built:** the issue's alternative, a column-direction wrap with an
"avoid break inside" flag. The `wrap` axis flows along rows only, and a
second direction is new layout work no task here needs.

`tests/resize.rs`, four tests, each injection red: no call at the start
of the pump (all four); the call without its comparison, told every pump
(the two once-per-change tests, :99 and :134); `Host::reasked` keeping
what was told (the adopt test, :148).

### T104.12 (#14)

The issue's own tree does not reproduce it, at `35155e2` or at
`34bfec63` (`docs/results-issues-2026-12-20.md`, "Filed after the
close"). `List::paint` (`hatch.rs`) culls a row by its box against the
surface (M92/T92.63's halving, T16.12's test), and a popup joins the
overlay list only when its own `paint` runs and defers it. So an open
`Anchor::At` popup in a row the surface did not show was laid out at its
anchor, on screen, and never deferred, drawn or hit; a press on it read
as an outside press.

**Built:** `List::place` records the rows that hold placed content with
area outside their own box (`floats`, refilled in place), and `paint`
does not cull them: one the walk visits is painted whatever the cull
says, and the ones it halved past or stopped before are painted after
it. Only for an item type that can defer (`List::DEFERS`, a `const`), so
a list of anything else never walks for them and its paint is unchanged.
A `Repeat` does not materialize a row outside its window at all; its
rustdoc now says a popup there does not exist until the row returns.

**What building found:** a `List` in a bare 200 px column gives each row
the room left, so rows past the bottom are squeezed to zero height at
y=200, not laid out below it; the cull caught them (`200 >= 200`) all
the same. The test puts the list in a `ScrollView`, where the rows lie
where they belong, and asserts each case's row position. Its first
"still culled" check read the session's frame, which drops whatever
falls outside the surface, so an injection that culled nothing passed
it; the check paints the `List` itself into a list that declares the
surface.

`tests/list_popup_cull.rs`, each injection red: `place` recording
nothing (all three); no pass over the rows the walk stopped before
(:123, :172); the walk's own test ignoring the recorded rows (the
overlapping list, :139); a list that can defer culling nothing (:174,
:181).

### T104.13 (#15)

Not popup-specific (`docs/results-issues-2026-12-20.md`, "Filed after
the close"). A derived row or column left a cross-`Fill` child out of its
cross extent, so that a `Fill` spacer cannot inflate a `Shrink` row to
the viewport, and stretched it in `place` afterwards. So a shrink column
of only fill children settled at 0, and a fill child's descendants were
measured against the looser bound the scans offered: a 120 px fill row
held two 300 px fill labels, and a popup's fill field grew to the window.

**Built:** where the container's own cross axis resolves from its content
(`ops::shrinks_across`), the derive lays each shown cross-`Fill` child
out once more with its cross axis unbounded, where `Fill` resolves to the
content (`resolve_self`), and counts that natural size; then, if any did,
once more at the extent the container settles on
(`ops::shrink_extent`, the box `settle` will resolve, less padding), so
its descendants are measured against it. A child with a margin keeps the
scans' path. A fill-height child still does not inflate a shrink row: its
natural height is its content's.

**What it costs:** `ops::HONOURS_SHRINK_FILL` is `rich-style`'s, so every
firmware is **+0** (`just firmware-delta`, all seven) and `just stack` is
unchanged. On a host, a column (seeded `width: Fill`) pays one comparison;
a row (seeded `height: Shrink`) checks each child's height, and only a
child that fills it is laid out the two more times — and under
`Boundaries` that subtree is laid out every frame, because the three
calls offer it three different limits and the boundary skips only on
equal ones. The frame arm has no such container (its `Ui` column is
`Fixed` across and its rows are a `List`'s labels).

**What building found:** `tests/cull_ink.rs` still pinned T104.12's gap
as open, and said to flip it when it closed; it is flipped in its own
commit (`acae4d63`), the menu case byte-identical and the card's shadow
still culled.

`tests/shrink_fill.rs`, each injection red: no natural pass (a shrink
column of a fill row and of a fill field both 0, :185); no pass at the
extent (the fill row's fill labels 0 + 0 inside 120, :171). The fourth
test holds the rule it refines both ways: a fill-height label leaves a
shrink row its content's 16 px, and a column that fills across is
unchanged at 600.

### T104.14–T104.18 (#18–#22)

Filed after the second close (`2ca52e56`); evaluated 2026-12-28 at
`2ca52e56` (`docs/results-issues-2026-12-20.md`, "Filed after the second
close") and built on the owner's word the same day. #18 reverses
M99/T99.14's Q9 (c) for one-line runs, on the owner's ruling (2026-12-28):
a run that fits on one line measures at its pen, and multi-line runs keep
the ceiled rule so their breaks cannot drift. Each task's section is
written as it lands.

### T104.14 (#18)

Under `Shaping::Basic` a run's box was the sum of `ceil(advance)` a
glyph, while its carets and glyphs ride the unrounded pen. A shrink
label was up to a pixel a glyph wider than its text ("Turn off
everywhere" 140 px against a pen of 132.08), and a run whose pen fitted
an offer its ceiled sum did not wrapped onto two lines.

**Built, on the owner's ruling** (2026-12-28, reversing M99/T99.14's
Q9 (c) for one-line runs): a run is laid out at its offer as before.
One that came back on one line is boxed at its pen or its ink, ceiled.
One that wrapped although it has no hard break and its pen fits is laid
out again on one line, boxed the same and no wider than the offer. The
painter lays a run out unbounded when its pen is within 0.01 px of its
rect. Wrapped runs keep the ceiled rule. `Shaping::Complex` already
sized by its pen, so the two modes now agree on a one-line box. No glyph
moved; `basic_placements.rs` is re-recorded for the box alone.
`docs/results-text.md` M104/T104.14 owns the figures.

**K104.14** (no bound was written before the build; K99.14's rule 5 on
its own arm was used) fired twice and holds on the third build: reading
every character's advance before the layout cost ×1.30; walking every
wrapped run ×1.03; a wrapped run past what rounding can explain is not
walked, and every row is inside its spread.

`tests/one_line_box.rs`, four tests, red at `0a71a7c1` on the box (four
of four runs wider than their pen) and on the fit (`iiiii` wrapped at
19 px). Injections, each red on its own assertion:
- the box keeps the ceiled sum (:73);
- no one-line layout when the pen fits (:89);
- the painter never fits (:91);
- the walk's skip bound without its pixel-a-glyph term (:149, "i " × 125
  at 14.47 px, painted on two rows);
- the bound's bearing slack reversed (:89).

**What building it found:** `ime_area.rs`' 380 px case had been chosen as
the width where `Complex`'s caret model fitted a Latin paragraph and
fontdue's ceiled paint did not. Now `Complex` paints it on one row and
`Basic`, whose area text is one multi-line run, still wraps it. The case
is held per mode, a 360 px case keeps a caret on a wrapped row under
both, and the difference is recorded as open for the owner
(`docs/results-text.md` M104/T104.14).

### T104.15 (#19)

`Modal::set_label` took a `&'static str`, and so did every other
`set_label`, `Button::set_name` and `Image::set_alt` (28 setters, one
type): a `SpokenName` held a `&'static str` and nothing else. A dialog
whose title is built from data could only be named by a fixed phrase.

**Built:** under `a11y` a `SpokenName` is a `Cow<'static, str>`, so a
literal is borrowed as before and a `String` is kept; without `a11y` it
is still zero-sized, so every firmware is **+0** (`just firmware-delta`,
all seven). Every setter takes `impl Into<SpokenName>`, so both spellings
reach all 28, and a setter that names an inner part (`Select`, `Chooser`,
`Picker`, `SearchField`) converts once and clones. It is no longer `Copy`,
and the getters answer `&str` (API breaks, D4); `Image` is `Clone` and no
longer `Copy` (`tests/image.rs` holds its "no pixels" claim by size now,
24 B), and so is `ShaderView` (built only under `cfg(fulgurite_shader)`,
so the task's own runs never compiled it: `just ci f4dfa1bf` refused it in
`gpu`, `live` and `selftest-build`, fixed in the commit after). A host
build with `a11y` carries 8 B more per named widget.

**Not built:** the issue's other option, a dialog named from a node in
its content (`aria-labelledby`); an owned name answers the issue.

`a11y_roles.rs` names the whole catalogue through its 37 setter calls
with `String`s (`catalogue::build_named`): 38 rows publish the run-time
name, and five name themselves by their drawn text or a part's fixed
name, listed. Injection: `From<String>` keeping nothing (38 of 38 wrong,
:944).

### T104.18 (#22)

A press outside an open menu closes it and is consumed, release
included (`pass::dismiss_outside`), so a press on a second menu's
opener only closed the first: a row of dropdowns took two presses a
move.

**Built:** `Popup::group: u8` and the leaf hook
`Node::dismissal_group`. When a press closes a grouped popup, the
pass walks the hit node's ancestors to the **nearest** one with a
direct child in that group. If the members there exclude the popup
being closed, the press is on another member's opener: it closes the
open one and is dispatched as if nothing had been open, so the
other opens in one press. The open popup alone there is its own
opener, and the press only closes it. Both there is ambiguous (the
tree does not say which control opens which), and the press is
consumed as before. Ungrouped popups are unchanged. Main table only:
a popup in an arena, or a press landing in one, keeps the old rule.
`firmware_interactive` +24 B `.text`, +44 B `.rodata` (bound 550).

**What building it found:** the first rule ("a press inside the open
popup's own parent only closes it") swallowed exactly the press it
should pass when two members share a parent. The test written for it
could not see that rule at all: removing it left the `PickList`
fixture green, because each chooser's popup has a parent of its own.
The shared-parent fixture is what showed it.

`tests/popup_group.rs` drives a whole press and release through
`dispatch_overlaid`: two grouped `PickList`s and a third member under
the root, and two buttons with two popups under one parent. Three
injections, each red on its own assertion:
- the group check off: one press on B's trigger leaves both closed
  (:146);
- "not the open one" off: the shared parent's press goes through
  (:272);
- the walk not stopping at the nearest member: A's own trigger
  reopens A through the root's member (:160).

### T104.16 (#20)

A `Popup` laid its content out against the whole window's height and
then clamped the placed box onto the window, so content taller than
the room under its anchor was moved up over the anchor: a
`height: fill` panel under a top bar slid up over the bar.

**Built:** `Popup::fit`, off by default. On, the content's height is
limited to the room on its anchor's side: below it for `Below` and
`At`, above it (less `above_by`) for `Above`. `Over` and
`WindowBottom` ignore it. The room is measured from where the popup
was last placed, the one position layout can know, since `place` runs
after layout and records the position open or closed. An anchor that
moves without a new layout of the popup is fitted to its old place
until the next one, and the window clamp still holds meanwhile
(rustdoc). Every firmware +0.

`tests/popup_fit.rs`: a 100 px bar, a fitted panel below it, and a
scroller with 1,000 px of content in a 400 px window. Unfitted it is
400 px at y 0, covering the bar (the setup asserted); fitted, 300 px
at y 100. `Above` with a 300 px bar gives 300 px at y 0. Injections:
`fit` ignored (both red, :54 and :62); `Above` measured as the room
below (:62).

### T104.17 (#21)

`Job::long` and the thread it buys existed (M91/T91.35: a subscription's
body runs on `fulgurite-sub-N`, never a pool worker), but only the
host's subscription diff set the flag; `drain_outbox`'s spawn and
`Host::reissue` both wrote `false`. So a job that blocks for minutes took
a worker for minutes, and on a small pool short jobs queued behind it.

**Built:** `App::long_job(Descriptor) -> bool`, provided and `false`, as
`job_for` and `failed` are (nothing wraps an `App`), and asked at both
spawn sites in the currently loaded build, so a re-issued job is asked
again. A long job keeps the ordinary job sender, so a cancel still stops
it, and it counts against `Program::workers`' `long` cap with the
subscriptions'. `#[derive(App)]` takes `long_jobs = path`, refused
without `jobs` (`fail_app_long_jobs_without_jobs.rs`).

`tests/long_job.rs` on a one-worker pool, each injection red: the outbox
spawn writing `long: false` (the held job on `fulgurite-job-0`, :127);
`reissue` writing it (the re-issued job on `fulgurite-job-0`, :163).
`tests/derive_app_hooks.rs`: the derive not emitting `long_job` (kind 2
answered short, :181).

### T104.19–T104.20 (#23, #24)

Filed after the third push (`356daa58`); evaluated 2026-12-29 at
`356daa58` (`docs/results-issues-2026-12-20.md`, "Filed after the third
close") and built on the owner's word the same day, #24 first, since the
application #23 is filed for answers Alt+Left and Alt+Right too. The
framework does not translate those keys into #23's request: they stay
keys for `on_key` (the owner's choice).

### T104.19 (#24)

A program answering Alt+Left and Alt+Right in `Program::on_key` got them
only with nothing focused. Three paths took them: a widget's `on_event`
matching Left and Right whatever the modifiers (29 focusable kinds
failed between it and the next path, not the two fields the issue names), the arrow-group rule moving focus
off a button, and the shell's `focus_owns` withholding them from a node
answering `Node::owns_arrows` even when it declined them.

**Built:** one rule, not an edit per widget. `Key::to_app(mods)` in
core names the presses: Left or Right with Alt or Super, outside macOS.
`pass::dispatch_at` returns them unconsumed before the focus ring, Tab,
the arrow group or any node is asked, and `focus_owns` does not claim
them, so they reach the accelerators and then `on_key`. macOS keeps
Alt+arrow as word movement and Command+arrow as the field's; Up and Down
stay the focused node's everywhere (Alt+Down opens a list).

`tests/app_arrows.rs` (widgets crate) enumerates the family: every
focusable node of the catalogue, closed and opened (37 nodes, 7 open
states), Alt and then Super with Left and Right, asserting the hook heard
both presses, focus stayed, and the whole tree's paint hashed the same.
Its controls: a plain Right moves the `TextInput`'s caret (the hash
changes) without reaching the hook, a plain Right on the `Button` moves
focus, and a pump with no input leaves the hash still. Red at the base:
106 failures across 29 kinds; without the pass's return alone, 92; without
`focus_owns`'s, 62. `tests/modifiers.rs` holds `to_app` itself (red with
Super dropped from it, at `Left with Mods(8)`).

### T104.20 (#23)

A mouse's back and forward buttons did nothing: `translate::pointer_button`
answered `None` for them, by T14.3's design ("a different vocabulary than
the buttons every mouse has"), and no hook on `Program` saw the press.

**Built, as the issue proposed:** `Event::Navigate { forward }`, 16 B like
every `Event`, addressed to the program as `Event::Menu` and
`Event::Theme` are. The driver hands it to `Hooks::app_event` and to no
node; the shell runs `Program::on_navigate(|state, forward| ->
KeyOutcome)`, installed by `Program::host` beside `on_theme`. The window
posts it on the press of `MouseButton::Back` or `Forward` (the new
`translate::navigate_button`) and of the `BrowserBack` or
`BrowserForward` named key, once, and nothing on the release, never a
`PointerDown` or a `Key`. With no hook nothing changes. An open modal
does not hold it back (the issue's open question, left to the hook: the
program knows whether its dialog is open). Alt+Left and Alt+Right are not
turned into it (the owner's choice): they reach `on_key` from any focus
since T104.19. The event matrix and `damage_covers.rs` decide the new
kind as they decide `Menu` and `Theme` (a hook's, reaching no node).

Not built: an agent input for it. The agent has none for `Menu` or
`Theme` either; a recorded session replays it, since it travels the one
queue.

`tests/translate.rs` (window crate), reversing its T14.3 pin: the side
buttons post one `Navigate` on the press and nothing on the release
(red with `navigate_button` answering `None`: `left: []`), and so do the
browser keys, with no `Key` (red with their branch skipped: `left: []`).
`tests/navigate_hook.rs` (shell), under `Everything` and
`Boundaries<256>`: back then forward reach the hook in order with a
`TextInput` focused, whose text, caret and focus stay, and `on_key` hears
nothing; an `Ignored` answer is unhandled; an open modal does not hold it
back; a program with no hook is told nothing. Red with the driver's
routing arm removed and with the shell's arm answering `false` (no
direction heard, `:122`, both strategies).

**Driven live on Xephyr** (a throwaway window outside the repository with
`on_navigate` and `on_key` printing what they hear, XTest input): X
buttons 8 and 9 printed back then forward once each, and so did the
`XF86Back` and `XF86Forward` keys, neither as a key; a plain Left and an
Alt+Left reached `on_key` as keys. winit 0.30.13 maps X11 buttons 8 and 9
and Wayland's side and extra buttons to `Back` and `Forward`.

## 3. Closing

One `just ci --no-reuse` at the last commit and `just ci-verify --close`
on it, cited in AGENT.md's queue entry; `just compare` and `just
frame-beside 6cbbc9eb` beside it (AGENT.md's close rule). The results
doc's table gains a "fixed in" column.

**Closed 2026-12-21: `just ci-verify --close c5890e17` green** (41
steps, 0 failed, 0 skipped, nothing reused; 4,472 s). The first run, at
the merge `ed6c42bd`, failed two steps on siblings T104.6 left, fixed in
`c5890e17`: clippy 1.94's `missing_const_for_thread_local` fires through
`thread_local!`'s expansion on `aarch64-linux-android` only, on a
`const` initializer (`just mobile-clippy`; allowed on a module around
`tests/repeat_classes.rs`'s one thread-local), and
`arena-sweep-first-map.sh` and `arena-sweep-tail-none.sh` quoted the
`ArenaMut` literal in `hatch.rs` without the `classed` field, so their
edits no longer applied. `just frame-beside 6cbbc9eb` holds all 12
judged rows (`+render (damage)` at 3,000 rows +6.3% median, the widest
plain row; `+paint +observe` +25.7%, under the owner's +30%); `just
compare`'s block is `docs/results-competitive.md` §8 at `c5890e17`.
