//! **The two lowerings of a `.lss` agree** — M61/T61.5, T61.0's item 5
//! (`docs/plan-lss.md`).
//!
//! `include_lss!` turns a sheet into `const` tokens at build time;
//! `lss::load` turns the same sheet into values at run time. They share
//! the parser and the lowering (`fulgurite_lss`) and nothing after
//! it, so a setter or a value mapped differently on one side is exactly
//! what this can see — named by rule and selector. **Only for a value
//! some sheet sets**: both sides map each enum by hand, and an arm no sheet
//! reaches is compared by nothing. `lss_every_variant.lss` sets every one,
//! and a test below asserts that it does (M91/T91.45, R-lss-4).
//!
//! Every `.lss` in the repository is compared by some test, and
//! `scripts/check_lss_coverage.sh` refuses one that is not. The sheets
//! whose trees live here are compared here; the tally's
//! (`examples/counter-window/app.lss`) and the showcase's
//! (`examples/showcase/showcase.lss`) beside their trees.

use fulgurite::{include_lss, Rule, StaticTree};
use fulgurite_shell::lss;
use fulgurite_widgets::ops::{Fixed, Label};

/// One tree carrying every id and class the sheets below name, so each
/// `include_lss!` passes its tree checks.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    #[widget_id("badge")]
    badge: Fixed,
    #[widget_class("note")]
    note: Label,
}

/// The tree `lss_every_variant.lss` names (M98/T98.18): [`Ui`]'s nodes and
/// a `#list` whose row template's root carries `.row`, so the sheet can
/// name `:selected`, a row's state, beside every other state.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Every {
    #[widget_id("title")]
    title: Label,
    #[widget_id("badge")]
    badge: Fixed,
    #[widget_class("note")]
    note: Label,
    #[widget_id("list")]
    list: fulgurite::prelude::Repeat<row_states::Row, ()>,
}

/// The tree `pass_compound.lss` names (M62/T62.5): compounds of an id and
/// a class, and of two classes.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Compound {
    #[widget_id("card")]
    #[widget_class("wide")]
    card: Label,
    #[widget_class("value", "pos")]
    value: Label,
}

/// The tree `pass_important.lss` names (M64/T64.5).
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Important {
    #[widget_id("title")]
    #[widget_class("loud")]
    title: Label,
}

/// The tree `pass_combinators.lss` names (M62/T62.6).
mod chains {
    use fulgurite::StaticTree;
    use fulgurite_widgets::ops::Label;

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    pub struct Inner {
        #[widget_class("z")]
        z: Label,
    }
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    pub struct Inner2 {
        #[widget_class("row", "y")]
        row: Inner,
    }
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    pub struct Ui {
        #[widget_id("card")]
        #[widget_class("x")]
        card: Inner2,
    }
}

/// The tree `pass_state.lss` names (M62/T62.7a): a `#card` holding a
/// `.title`, and a `#go` button; `pass_nested.lss` and its written-out
/// twin name the same (M64/T64.2).
mod states {
    use fulgurite::StaticTree;
    use fulgurite_widgets::ops::{Button, Label};

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    pub struct Card {
        #[widget_class("title")]
        title: Label,
    }
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    pub struct Ui {
        #[widget_id("card")]
        card: Card,
        #[widget_id("go")]
        go: Button<()>,
    }
}

/// The row templates `pass_arena_names.lss` names (M91/T91.42): ids that
/// exist only in a `Repeat`'s, a `List`'s, and a `Repeat`'s under a
/// `ScrollView` and under a `Popup`.
mod rows {
    use fulgurite::prelude::{List, Repeat};
    use fulgurite::StaticTree;
    use fulgurite_widgets::ops::Label;
    use fulgurite_widgets::{Popup, ScrollView};

    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 0.0)]
    pub struct Row {
        #[widget_id("cell")]
        #[widget_class("cell-note")]
        cell: Label,
    }
    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 0.0)]
    pub struct Item {
        #[widget_id("item")]
        item: Label,
    }
    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 0.0)]
    pub struct SRow {
        #[widget_id("scell")]
        cell: Label,
    }
    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 0.0)]
    pub struct PRow {
        #[widget_id("pcell")]
        cell: Label,
    }
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    pub struct Rows {
        #[widget_id("title")]
        title: Label,
        rows: Repeat<Row, ()>,
        items: List<Item>,
        scrolled: ScrollView<Repeat<SRow, ()>>,
        popped: Popup<Repeat<PRow, ()>>,
    }
}

/// The tree `pass_row_states.lss` names (M64/T64.15): a `#title`, and a
/// `#list` repeater whose row template's root carries `.row`.
mod row_states {
    use fulgurite::prelude::Repeat;
    use fulgurite::StaticTree;
    use fulgurite_widgets::ops::Label;

    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 0.0)]
    #[widget_class("row")]
    pub struct Row {
        cell: Label,
    }
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    pub struct Ui {
        #[widget_id("title")]
        title: Label,
        #[widget_id("list")]
        list: Repeat<Row, ()>,
    }
}

/// The tree `pass_selected_kind.lss` names (M94/T94.4): a `Repeat` whose
/// template's root is a label.
mod selected_kind {
    use fulgurite::prelude::Repeat;
    use fulgurite::StaticTree;
    use fulgurite_widgets::ops::Label;

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    pub struct Ui {
        title: Label,
        rows: Repeat<Label, ()>,
    }
}

fn root(rel: &str) -> String {
    format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR"))
}

/// Compare, rule by rule, and say which differ.
fn same(what: &str, compiled: &[Rule], read: &[Rule]) -> Vec<String> {
    println!("{what}: include_lss! {} rules, load {} rules", compiled.len(), read.len());
    let mut out: Vec<String> = compiled
        .iter()
        .zip(read)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, (a, b))| format!("{what}: rule {i} ({:?}) differs:\n  include_lss!: {a:?}\n  load:         {b:?}", a.selector))
        .collect();
    if compiled.len() != read.len() {
        out.push(format!("{what}: {} rules compiled, {} read", compiled.len(), read.len()));
    }
    out
}

#[test]
fn include_lss_and_load_agree_on_every_sheet_here() {
    // Each sheet's path is on a line of its own, beside the `include_lss!`
    // of it: `scripts/check_lss_coverage.sh` reads this file for both.
    let cases: [(&str, &[Rule], Option<&str>); 19] = [
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_selected_kind.lss",
            include_lss!(selected_kind::Ui, "../../fulgurite-macros/tests/ui-lss/pass_selected_kind.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_row_states.lss",
            include_lss!(row_states::Ui, "../../fulgurite-macros/tests/ui-lss/pass_row_states.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_eight_steps.lss",
            include_lss!(Ui, "../../fulgurite-macros/tests/ui-lss/pass_eight_steps.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_combinators.lss",
            include_lss!(chains::Ui, "../../fulgurite-macros/tests/ui-lss/pass_combinators.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_compound.lss",
            include_lss!(Compound, "../../fulgurite-macros/tests/ui-lss/pass_compound.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_state.lss",
            include_lss!(states::Ui, "../../fulgurite-macros/tests/ui-lss/pass_state.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_arena_names.lss",
            include_lss!(rows::Rows, "../../fulgurite-macros/tests/ui-lss/pass_arena_names.lss"),
            None,
        ),
        // M64/T64.2: a nested sheet and its written-out twin, each read
        // both ways, in the top-level rules and in an `@sheet` block.
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_nested.lss",
            include_lss!(states::Ui, "../../fulgurite-macros/tests/ui-lss/pass_nested.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_nested.lss",
            include_lss!(states::Ui, "../../fulgurite-macros/tests/ui-lss/pass_nested.lss", loud),
            Some("loud"),
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_nested_flat.lss",
            include_lss!(states::Ui, "../../fulgurite-macros/tests/ui-lss/pass_nested_flat.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_nested_flat.lss",
            include_lss!(states::Ui, "../../fulgurite-macros/tests/ui-lss/pass_nested_flat.lss", loud),
            Some("loud"),
        ),
        // M64/T64.3: `calc(..)` and `s`, and the same sheet written out.
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_calc.lss",
            include_lss!(Ui, "../../fulgurite-macros/tests/ui-lss/pass_calc.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_calc_flat.lss",
            include_lss!(Ui, "../../fulgurite-macros/tests/ui-lss/pass_calc_flat.lss"),
            None,
        ),
        // M64/T64.5: an `!important` declaration, split into the tier.
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_important.lss",
            include_lss!(Important, "../../fulgurite-macros/tests/ui-lss/pass_important.lss"),
            None,
        ),
        (
            "crates/fulgurite-shell/tests/lss_every_variant.lss",
            include_lss!(Every, "lss_every_variant.lss"),
            None,
        ),
        (
            "fixtures/embedded/src/sheet.lss",
            include_lss!(Ui, "../../../fixtures/embedded/src/sheet.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_accept.lss",
            include_lss!(Ui, "../../fulgurite-macros/tests/ui-lss/pass_accept.lss"),
            None,
        ),
        (
            "crates/fulgurite-macros/tests/ui-lss/pass_accept.lss",
            include_lss!(Ui, "../../fulgurite-macros/tests/ui-lss/pass_accept.lss", loud),
            Some("loud"),
        ),
        (
            "crates/fulgurite-agent/tests/lss_kind.lss",
            include_lss!(Ui, "../../fulgurite-agent/tests/lss_kind.lss"),
            None,
        ),
    ];
    let mut differ = Vec::new();
    for (path, compiled, block) in cases {
        let read = lss::load(root(path), block).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert!(!compiled.is_empty(), "setup: {path} lowered to no rules");
        differ.extend(same(&format!("{path} {block:?}"), compiled, &read));
    }
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}

/// **The sheet that makes the comparison above see every arm** — M91/T91.45
/// (R-lss-4). Both lowerings map each enum by hand, so a comparison sees
/// an arm only when some sheet sets that value. This asserts, of
/// `lss_every_variant.lss`, that every `Role`, `Align`, `Cursor`,
/// `TextOverflow`, `TextAlign` (M63/T63.3) and `Length` form, both `bool`s, every property's setter,
/// every role setter and every state in `lower::STATES` (M98/T98.18) is the **effective** value of some rule: a setter
/// called again later in the same rule is overwritten in the `Patch`, and
/// what is overwritten is not compared. A variant added to the lowering's
/// mirror fails this until the sheet sets it.
#[test]
fn the_every_variant_sheet_sets_every_variant_the_lowering_maps() {
    use fulgurite_lss::lower::{self, Length, Val, PROPERTIES};
    let path = root("crates/fulgurite-shell/tests/lss_every_variant.lss");
    let sheet = fulgurite_lss::compile(&std::fs::read_to_string(&path).expect("the sheet"))
        .unwrap_or_else(|e| panic!("{path}: {e:?}"));
    // The effective setters: per rule, the last call of each method.
    let mut seen: Vec<(&str, Val)> = Vec::new();
    for r in sheet.all_rules() {
        let mut last: Vec<(&str, Val)> = Vec::new();
        for s in &r.setters {
            last.retain(|(m, _)| *m != s.method);
            last.push((s.method, s.value));
        }
        seen.extend(last);
    }
    let mut missing: Vec<String> = Vec::new();
    let mut want = |what: String, hit: bool| {
        if !hit {
            missing.push(what);
        }
    };
    let mut wanted = 0;
    for r in lower::Role::ALL {
        wanted += 1;
        want(format!("role ${}", r.keyword()), seen.iter().any(|(_, v)| *v == Val::Role(*r)));
    }
    for a in lower::Align::ALL {
        wanted += 1;
        want(format!("align {}", a.keyword()), seen.iter().any(|(_, v)| *v == Val::Align(*a)));
    }
    for c in lower::Cursor::ALL {
        wanted += 1;
        want(format!("cursor {}", c.keyword()), seen.iter().any(|(_, v)| *v == Val::Cursor(*c)));
    }
    for o in lower::TextOverflow::ALL {
        wanted += 1;
        want(format!("text-overflow {}", o.keyword()), seen.iter().any(|(_, v)| *v == Val::TextOverflow(*o)));
    }
    for a in lower::TextAlign::ALL {
        wanted += 1;
        want(format!("text-align {}", a.keyword()), seen.iter().any(|(_, v)| *v == Val::TextAlign(*a)));
    }
    for j in lower::Justify::ALL {
        wanted += 1;
        want(format!("justify-content {}", j.keyword()), seen.iter().any(|(_, v)| *v == Val::Justify(*j)));
    }
    for o in lower::Overflow::ALL {
        wanted += 1;
        want(format!("overflow {}", o.keyword()), seen.iter().any(|(_, v)| *v == Val::Overflow(*o)));
    }
    for d in lower::TextDecoration::ALL {
        wanted += 1;
        want(format!("text-decoration {}", d.keyword()), seen.iter().any(|(_, v)| *v == Val::TextDecoration(*d)));
    }
    type Is = fn(&Length) -> bool;
    let forms: [(&str, Is); 4] = [
        ("fixed", |l| matches!(l, Length::Fixed(_))),
        ("shrink", |l| matches!(l, Length::Shrink)),
        ("fill(n)", |l| matches!(l, Length::FillPortion(_))),
        ("flexible(n)", |l| matches!(l, Length::Flexible(_))),
    ];
    for (name, is) in forms {
        wanted += 1;
        want(format!("length {name}"), seen.iter().any(|(_, v)| matches!(v, Val::Length(l) if is(l))));
    }
    for b in [true, false] {
        wanted += 1;
        want(format!("bool {b}"), seen.iter().any(|(_, v)| *v == Val::Bool(b)));
    }
    for p in PROPERTIES {
        for m in std::iter::once(p.setter).chain(p.role_setter) {
            wanted += 1;
            want(format!("setter {m} ({})", p.name), seen.iter().any(|(s, _)| *s == m));
        }
    }
    // M63/T63.6: the setters a declaration calls beside its row's.
    for a in lower::ALSO {
        wanted += 1;
        want(format!("setter {} ({})", a.also_setter, a.property), seen.iter().any(|(s, _)| *s == a.also_setter));
    }
    // M98/T98.18 (R-m-core-style-lss-3): every state, since `state()` maps
    // each by hand too. `STATES` is a table of strings, so it is iterated:
    // a row added to it is wanted here before any sheet names it.
    for (name, _) in lower::STATES {
        wanted += 1;
        want(
            format!("state :{name}"),
            sheet.all_rules().any(|r| r.selector.all_parts().any(|p| matches!(p, fulgurite_lss::ast::Part::State(n) if n == name))),
        );
    }
    println!("every-variant sheet: {} effective setters; {} of {wanted} wanted values set", seen.len(), wanted - missing.len());
    assert!(wanted >= 60, "setup: only {wanted} values wanted -- the mirrors or the table read empty");
    assert!(missing.is_empty(), "the every-variant sheet does not set: {}", missing.join(", "));
}

/// **Every state the lowering accepts, the run-time reader reads** —
/// M98/T98.18 (R-m-core-style-lss-3). `lower::STATES` is a table of
/// strings, so nothing can match it exhaustively: this iterates it and
/// loads one rule per state through `lss::load_str`. A row the core and the
/// lowering gained with no arm in the reader's `state()` is a load error
/// here, by name, as a live window would report it; it was an
/// `unreachable!` panic. That every arm maps to the constant `include_lss!`
/// emits is the comparison above, over `lss_every_variant.lss`, which the
/// every-variant test holds to naming every state.
#[test]
fn every_state_the_lowering_accepts_loads_through_the_run_time_reader() {
    use fulgurite_lss::lower::STATES;
    let mut bad = Vec::new();
    for (name, konst) in STATES {
        // A row template's root, so a row state is accepted as any other.
        let src = format!(".row:{name} {{ color: #010203; }}\n");
        match lss::load_str("states.lss", &src, None) {
            Ok(rules) if rules.len() == 1 => {}
            Ok(rules) => bad.push(format!(":{name} ({konst}): {} rules read, not 1", rules.len())),
            Err(e) => bad.push(format!(":{name} ({konst}): load error: {e}")),
        }
    }
    println!("states read: {} of {} ({:?})", STATES.len() - bad.len(), STATES.len(), STATES.iter().map(|(n, _)| *n).collect::<Vec<_>>());
    assert!(STATES.len() >= 11, "setup: only {} states in the table", STATES.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The refusing direction: every `.lss` the macro refuses, `load` refuses
/// with the same message — read off the case's pinned `.stderr`.
#[test]
fn load_refuses_every_sheet_the_macro_refuses_with_the_same_message() {
    let dir = root("crates/fulgurite-macros/tests/ui-lss");
    let mut checked = 0;
    let mut wrong = Vec::new();
    let mut entries: Vec<_> = std::fs::read_dir(&dir).expect("ui-lss").map(|e| e.expect("entry").path()).collect();
    entries.sort();
    for lss_path in entries {
        let name = lss_path.file_name().unwrap().to_string_lossy().into_owned();
        if !(name.starts_with("fail_") && name.ends_with(".lss")) {
            continue;
        }
        let stderr = std::fs::read_to_string(lss_path.with_extension("stderr")).expect("a pinned .stderr");
        // Only the cases whose error is in the file itself: the macro's
        // own (`no @sheet`) are about the invocation, not the sheet. The
        // macro names the file by its resolved path (M91/T91.44, R-lss-7),
        // which trybuild writes as `$DIR/tests/ui-lss/<name>`.
        let first = stderr.lines().next().unwrap_or("");
        if !first.starts_with("error: ") || first.contains("include_lss!:") || !first.contains(&format!("/{name}:")) {
            continue;
        }
        checked += 1;
        match lss::load(&lss_path, None) {
            Ok(rules) => wrong.push(format!("{name}: load accepted it, {} rules", rules.len())),
            Err(e) => {
                for m in &e.messages {
                    let tail = m.rsplit_once(&format!("{name}:")).map_or(m.as_str(), |(_, t)| t);
                    let pinned = format!("/{name}:{tail}");
                    if !stderr.contains(&pinned) {
                        wrong.push(format!("{name}: load says {m:?}, which the .stderr does not"));
                    }
                }
            }
        }
    }
    println!("{checked} refused sheets compared (bound >= 18)");
    assert!(checked >= 18, "setup: only {checked} refused sheets found in {dir}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
