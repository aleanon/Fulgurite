//! T61.1's gate (`docs/plan-lss.md`): the parser round-trips every
//! construct v1 accepts, and refuses every §2.1 refusal with its own
//! message, at the line and column where it starts.

use crate::ast::*;
use crate::parse;

/// Every construct the grammar accepts, once.
const ACCEPTED: &str = r#"
/* a block comment */
// a line comment
@tokens {
    ink: #f1f5fbff;
    gap: 6px;
    weight: 600;
}

* { spacing: $gap; }
label { color: $ink; font-weight: $weight; }
.note { color: $muted; background: #16202c; }
#title, #badge, Page {
    width: fixed(120px);
    height: 40px;
    padding: 4px 8px 2px 1px;
    align: center;
    hover-dim: 0.07;
    width: fill(2)
}

@sheet loud {
    #title { font-size: 24px; color: $accent; }
    .note { visible: false; }
}
"#;

fn ok(src: &str) -> Stylesheet {
    let (sheet, errs) = parse(src);
    assert!(errs.is_empty(), "unexpected errors: {:#?}", errs.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>());
    sheet
}

#[test]
fn every_accepted_construct_parses_and_round_trips() {
    let sheet = ok(ACCEPTED);
    let printed = sheet.to_string();
    println!("{printed}");
    // Round trip: printing and re-parsing gives the same text again.
    let again = ok(&printed);
    assert_eq!(again.to_string(), printed, "print(parse(print(parse(src)))) differs");

    // And the structure is the one written, not merely a stable one.
    assert_eq!(sheet.items.len(), 6, "tokens, four rules, one sheet: {:#?}", sheet.items);
    let Item::Tokens(tokens) = &sheet.items[0] else { panic!("item 0 is {:?}", sheet.items[0]) };
    assert_eq!(tokens.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(), ["ink", "gap", "weight"]);
    assert_eq!(tokens[0].value, Value::Color([0xf1, 0xf5, 0xfb, 0xff]));
    assert_eq!(tokens[1].value, Value::Number("6".into(), Unit::Px));
    let Item::Rule(any) = &sheet.items[1] else { panic!() };
    assert_eq!(any.selectors[0].parts, [Part::Any]);
    assert_eq!(any.declarations[0].value, Value::Var("gap".into()));
    let Item::Rule(list) = &sheet.items[4] else { panic!() };
    assert_eq!(
        list.selectors.iter().map(|s| s.parts[0].clone()).collect::<Vec<_>>(),
        [Part::Id("title".into()), Part::Id("badge".into()), Part::Kind("Page".into())]
    );
    assert_eq!(list.selectors[1].span, Span { line: 13, col: 9 }, "a selector's span is where it starts");
    let d = &list.declarations;
    assert_eq!(d[0].value, Value::Function("fixed".into(), vec![Value::Number("120".into(), Unit::Px)]));
    assert_eq!(
        d[2].value,
        Value::List(vec![
            Value::Number("4".into(), Unit::Px),
            Value::Number("8".into(), Unit::Px),
            Value::Number("2".into(), Unit::Px),
            Value::Number("1".into(), Unit::Px),
        ])
    );
    assert_eq!(d[4].value, Value::Number("0.07".into(), Unit::None), "the number's text is kept");
    assert_eq!(d.len(), 6, "the last declaration may omit its `;`");
    let Item::Sheet(loud) = &sheet.items[5] else { panic!() };
    assert_eq!(loud.name, "loud");
    assert_eq!(loud.rules.len(), 2);
    assert_eq!(loud.span, Span { line: 22, col: 1 });
}

/// `(what, source, the message must contain, line, col)`.
const REFUSED: &[(&str, &str, &str, u32, u32)] = &[
    // `.value.pos` and `button#go` were refused here until M62/T62.5;
    // they are accepted now (`compounds_parse_and_lower_in_specificity_order`).
    ("empty class in a compound", "#t. { color: #ffffff; }", "expected a class name after `.`", 1, 1),
    // `#title label` and `#title > label` were refused here until
    // M62/T62.6 (`combinators_parse_nearest_first_and_lower_in_order`).
    ("dangling child", "#title > { color: #ffffff; }", "expected a selector after `>`", 1, 8),
    // `#title:hovered` was refused here until M62/T62.7a; a state is
    // the lowering's to judge now (`states_lower_as_classes_and_v1_has_eight`).
    ("empty state", "#title: { color: #ffffff; }", "expected a state name after `:`", 1, 1),
    // A nested rule was refused here until M64/T64.2
    // (`t64_2_a_nested_rule_lowers_as_its_written_out_sheet`); `&` is
    // refused where there is nothing to nest in, and past the start of a
    // nested selector, and a rule nests at most `MAX_NESTING` deep.
    ("top-level amp", "&:hovered { color: #000000; }", "`&` at the top level", 1, 1),
    ("amp in sheet", "@sheet a {\n  & .x { color: #000000; }\n}", "`&` at the top level", 2, 3),
    ("amp past the start", "#t {\n    .x & { color: #000000; }\n}", "`&` stands only at the start", 2, 8),
    (
        "nested nine deep",
        "#a { #b { #c { #d { #e { #f { #g { #h { #i { #j { color: #000000; } } } } } } } } } }",
        "rules nest at most 8 deep",
        1,
        46,
    ),
    // `@media` parses since M64/T64.7; CSS's range syntax does not.
    ("media range", "@media (width > 400px) { #t { font-size: 20px; } }", "range syntax is not in v1", 1, 15),
    ("media nested", "@media (min-width: 4px) { @media (max-width: 9px) { } }", "`@media` does not nest", 1, 27),
    ("media type", "@media screen and (min-width: 4px) { }", "`screen`: a v1 media query", 1, 8),
    ("media or", "@media (min-width: 4px) or (max-width: 9px) { }", "`or` is not in v1", 1, 25),
    ("media no paren", "@media min-width: 4px { }", "expected `(` to start a media condition", 1, 8),
    ("keyframes", "@keyframes pulse { 0% { color: #ffffff; } }", "`@keyframes` is not in v1", 1, 1),
    // M64/T64.16: what stays Lumen's (plan §7) says why.
    ("container query", "@container (min-width: 4px) { }", "`@container` is not in v1: a container query asks", 1, 1),
    ("next sibling", "a + b { width: 1px; }", "found `+`: v1 has no sibling combinator", 1, 3),
    ("any sibling", "a ~ b { width: 1px; }", "found `~`: v1 has no sibling combinator", 1, 3),
    // M62/T62.3: `@theme` parses (its lowering refuses what is not a
    // theme); only its block's shape is the parser's.
    ("theme twice", "@theme dark { }\n@theme dark { }", "`@theme dark` is defined twice (first at 1:1)", 2, 1),
    ("theme in sheet", "@sheet a { @theme dark { } }", "`@theme` belongs at the top level", 1, 12),
    ("theme role twice", "@theme dark { accent: #000000; accent: #ffffff; }", "role `accent` is defined twice (first at 1:15)", 1, 32),
    // A theme of its own name (2026-11-23): defined twice like any other,
    // whatever it extends, and `extends` must name something.
    ("own theme twice", "@theme ocean extends dark { }\n@theme ocean extends light { }", "`@theme ocean` is defined twice (first at 1:1)", 2, 1),
    ("extends nothing", "@theme ocean extends { }", "expected a theme to extend after `@theme ocean extends`", 1, 22),
    ("unknown at-rule", "@import \"x.lss\";", "unknown at-rule `@import`", 1, 1),
    // M64/T64.5: `!important` ends a declaration; a misspelling is
    // refused by name.
    ("important misspelt", "#t { color: #ffffff !importnt; }", "expected `important` after `!`, found `importnt`", 1, 22),
    ("bang alone", "#t { color: #ffffff !; }", "expected `important` after `!`, found `;`", 1, 22),
    // M91/T91.4, R-lss-1: inside a function's parentheses this looped the
    // parser until memory ran out. `tests/hostile.rs` runs it, and the
    // fuzz corpus, under an allocation ceiling and a deadline. Since
    // M64/T64.5 the `!` ends the declaration, so the function is unclosed.
    ("important in a function", "#t { width: fixed(12px !important); }", "expected `)` to close `fixed(`", 1, 24),
    ("bad hex", "#t { color: #12345; }", "invalid colour `#12345`", 1, 13),
    ("bad unit", "#t { font-size: 12em; }", "unknown unit in `12em`", 1, 17),
    ("comma value", "#t { padding: 1px, 2px; }", "`,` in the value of `padding`", 1, 18),
    ("no value", "#t { color: ; }", "expected a value for `color`", 1, 13),
    ("no colon", "#t { color #ffffff; }", "expected `:` after `color`", 1, 12),
    ("tokens in sheet", "@sheet a { @tokens { x: 1; } }", "`@tokens` belongs at the top level", 1, 12),
    ("sheet twice", "@sheet a { }\n@sheet a { }", "`@sheet a` is defined twice (first at 1:1)", 2, 1),
    ("token twice", "@tokens { x: 1px; x: 2px; }", "token `$x` is defined twice (first at 1:11)", 1, 19),
    ("stray brace", "}", "unmatched `}`", 1, 1),
    ("unclosed", "#t { color: #ffffff;", "expected `}` before the end of the file", 1, 21),
    // M97/T97.24, R-k-core-style-lss-2: a bare `#` lowered to `Id("")`,
    // which the core reads as "every unnamed node", refused as a bare `.`.
    ("empty id", "# { color: #ff0000; }", "expected an id after `#`", 1, 1),
    ("empty id in a chain", "#a # { color: #ff0000; }", "expected an id after `#`", 1, 1),
    // R-k-core-style-lss-3: an unclosed `/*` took every rule after it, at
    // build time and live, and said nothing. (Its twin, an unclosed `"`,
    // is never silent: no value lowers a string, and the block it opens in
    // never closes.)
    ("unclosed comment", ".a { color: #ff0000; } /* note\n.b { color: #00ff00; }", "an unclosed `/*`", 1, 24),
];

#[test]
fn every_refusal_is_an_error_naming_its_reason_at_its_line_and_column() {
    let mut failures = Vec::new();
    for &(what, src, want, line, col) in REFUSED {
        let (_, errs) = parse(src);
        let shown: Vec<String> = errs.iter().map(|e| e.at("t.lss")).collect();
        println!("{what:>16}: {shown:?}");
        let hit = errs.iter().find(|e| e.msg.contains(want));
        match hit {
            None => failures.push(format!("{what}: no error contains {want:?}; got {shown:?}")),
            Some(e) if e.span != (Span { line, col }) => failures.push(format!(
                "{what}: at {}:{}, want {line}:{col}",
                e.span.line, e.span.col
            )),
            Some(_) => {}
        }
    }
    assert!(failures.is_empty(), "{} of {} refusals wrong:\n{}", failures.len(), REFUSED.len(), failures.join("\n"));
}

/// Refused, not ignored: a refused rule contributes no rule, and the
/// rules around it still parse — and still report their own errors.
#[test]
fn a_refusal_drops_its_rule_and_keeps_parsing() {
    let (sheet, errs) = parse(".a: { color: #ffffff; }\n#ok { color: #000000; }\n#t { color: #1234; }");
    let msgs: Vec<String> = errs.iter().map(|e| e.at("t.lss")).collect();
    println!("{msgs:?}");
    assert_eq!(errs.len(), 2, "the nameless state and the bad colour: {msgs:?}");
    // The state rule is gone; `#t` keeps its selector and loses the
    // declaration that was refused. (A sheet with any error is rejected
    // whole by every consumer, so this is only about finding the rest.)
    let kept: Vec<(String, usize)> = sheet
        .items
        .iter()
        .map(|i| match i {
            Item::Rule(r) => (r.selectors[0].to_string(), r.declarations.len()),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(kept, [("#ok".to_string(), 1), ("#t".to_string(), 0)]);
}

// ---- T61.2: lowering -------------------------------------------------

use crate::compile;
use crate::lower::{
    Align, Base, Cursor, Edges, Justify, Length, Role, Rule as LRule, Setter, TextAlign, TextOverflow, Val, PROPERTIES, THEMES,
};

fn lowered(src: &str) -> crate::Sheet {
    compile(src).unwrap_or_else(|e| panic!("{:#?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()))
}

fn set(method: &'static str, value: Val) -> Setter {
    Setter { method, value }
}

#[test]
fn every_property_lowers_to_its_setter() {
    let s = lowered(
        "@tokens { ink: #f1f5fbff; gap: 6px; }
         #a {
            width: 12px; height: fixed(40px); padding: 4px 8px; spacing: $gap;
            align: center; visible: false; cursor: not-allowed; focus-ring: 2px;
            color: $ink; background: $surface; border-width: 1px; border-color: $focus;
            border-radius: 8px; font-size: 15px; font-weight: 600; box-shadow: 12px;
            pressed-dim: 0.15; hover-dim: 0.07; disabled: true; line-height: 1.5;
            text-overflow: ellipsis; background-fill: 1; transition-duration: 150ms;
            text-align: center; opacity: 0.25; justify-content: space-between; row-gap: 12px;
            align-self: end; overflow: clip; text-decoration: underline;
         }
         #b { width: fill; height: shrink; padding: 1px 2px 3px; color: #10203040; }
         #c { width: fill(3); padding: 1px 2px 3px 4px; }
         #e { padding-top: 1px; padding-right: 2px; padding-bottom: 3px; padding-left: 0px; }
         #d { width: flexible; height: flexible(2); }
         #f { min-width: 40px; max-width: 200px; min-height: 10px; max-height: 80px; aspect-ratio: 16 / 9; }
         #g { margin: 1px 2px; margin-top: 0px; margin-right: 3px; margin-bottom: 255px; margin-left: 4px; }",
    );
    let want_a = vec![
        set("width", Val::Length(Length::Fixed(12.0))),
        set("height", Val::Length(Length::Fixed(40.0))),
        set("padding", Val::Edges(Edges { left: 8.0, right: 8.0, top: 4.0, bottom: 4.0 })),
        set("spacing", Val::F32(6.0)),
        set("align", Val::Align(Align::Center)),
        set("visible", Val::Bool(false)),
        set("cursor", Val::Cursor(Cursor::NotAllowed)),
        set("focus_ring", Val::U8(2)),
        set("color", Val::Color([0xf1, 0xf5, 0xfb, 0xff])),
        set("background_role", Val::Role(Role::Surface)),
        set("border_width", Val::U8(1)),
        set("border_color_role", Val::Role(Role::Focus)),
        set("radius", Val::F32(8.0)),
        set("font_size", Val::F32(15.0)),
        set("font_weight", Val::F32(600.0)),
        // M100/T100.32: the whole shadow, the drop and default colour.
        set("box_shadow", Val::ShadowDrop(12.0)),
        set("pressed_dim", Val::F32(0.15)),
        set("hover_dim", Val::F32(0.07)),
        set("disabled", Val::Bool(true)),
        set("line_height", Val::F32(1.5)),
        set("overflow", Val::TextOverflow(TextOverflow::Ellipsis)),
        set("background_fill", Val::U8(1)),
        set("transition_ms", Val::Millis(150)),
        set("text_align", Val::TextAlign(TextAlign::Center)),
        set("opacity", Val::F32(0.25)),
        set("justify", Val::Justify(Justify::SpaceBetween)),
        set("line_gap", Val::F32(12.0)),
        set("align_self", Val::Align(Align::End)),
        set("box_overflow", Val::Overflow(crate::lower::Overflow::Clip)),
        set("text_decoration", Val::TextDecoration(crate::lower::TextDecoration::Underline)),
    ];
    assert_eq!(s.base[0].setters, want_a);
    assert_eq!(
        s.base[1].setters,
        vec![
            set("width", Val::Length(Length::FillPortion(1))),
            set("height", Val::Length(Length::Shrink)),
            set("padding", Val::Edges(Edges { left: 2.0, right: 2.0, top: 1.0, bottom: 3.0 })),
            set("color", Val::Color([0x10, 0x20, 0x30, 0x40])),
        ]
    );
    assert_eq!(
        s.base[2].setters,
        vec![
            set("width", Val::Length(Length::FillPortion(3))),
            set("padding", Val::Edges(Edges { left: 4.0, right: 2.0, top: 1.0, bottom: 3.0 })),
        ]
    );
    // M62/T62.1: the longhands, each its own setter; `0px` is accepted.
    assert_eq!(
        s.base[3].setters,
        vec![
            set("padding_top", Val::F32(1.0)),
            set("padding_right", Val::F32(2.0)),
            set("padding_bottom", Val::F32(3.0)),
            set("padding_left", Val::F32(0.0)),
        ]
    );
    // M85/T85.1: `flexible` is `flexible(1)`, beside `fill`'s two spellings.
    assert_eq!(
        s.base[4].setters,
        vec![
            set("width", Val::Length(Length::Flexible(1))),
            set("height", Val::Length(Length::Flexible(2))),
        ]
    );
    // M63/T63.1: the size limits and the ratio, as the `f32`s the setters take.
    assert_eq!(
        s.base[5].setters,
        vec![
            set("min_width", Val::F32(40.0)),
            set("max_width", Val::F32(200.0)),
            set("min_height", Val::F32(10.0)),
            set("max_height", Val::F32(80.0)),
            set("aspect_ratio", Val::F32(16.0 / 9.0)),
        ]
    );
    // M63/T63.2: the margin and its longhands, `0px` and `255px` at either
    // end of the range.
    assert_eq!(
        s.base[6].setters,
        vec![
            set("margin", Val::Edges(Edges { left: 2.0, right: 2.0, top: 1.0, bottom: 1.0 })),
            set("margin_top", Val::F32(0.0)),
            set("margin_right", Val::F32(3.0)),
            set("margin_bottom", Val::F32(255.0)),
            set("margin_left", Val::F32(4.0)),
        ]
    );
    // Every property in the table was exercised above.
    let used: Vec<&str> = s.base.iter().flat_map(|r| r.setters.iter().map(|x| x.method)).collect();
    for p in PROPERTIES {
        assert!(
            used.contains(&p.setter)
                || p.role_setter.is_some_and(|r| used.contains(&r))
                // M100/T100.32: `box-shadow: 12px` lowers to its `ALSO`
                // setter `box_shadow`, not the row's `shadow`.
                || crate::lower::ALSO.iter().any(|a| a.property == p.name && used.contains(&a.also_setter)),
            "property `{}` is not exercised by this test",
            p.name
        );
    }
}

/// M86/T86.1, the accept direction of the `Takes::Millis` refusals: both
/// ends of the range lower, unrounded.
#[test]
fn a_duration_at_either_end_of_its_range_is_accepted() {
    let s = lowered("#a { transition-duration: 0ms; }\n#b { transition-duration: 2550ms; }");
    println!("0ms -> {:?}, 2550ms -> {:?}", s.base[0].setters, s.base[1].setters);
    assert_eq!(s.base[0].setters, vec![set("transition_ms", Val::Millis(0))]);
    assert_eq!(s.base[1].setters, vec![set("transition_ms", Val::Millis(2550))]);
}

#[test]
fn a_decimal_is_the_f32_a_person_would_type() {
    // Through f64 first, 0.07 and 0.15 could round twice; the text goes
    // straight to f32, so each is the literal's value bit for bit.
    let s = lowered("#a { hover-dim: 0.07; pressed-dim: 0.15; font-size: 13.3px; }");
    let bits: Vec<u32> = s.base[0]
        .setters
        .iter()
        .map(|x| match x.value {
            Val::F32(v) => v.to_bits(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(bits, [0.07f32.to_bits(), 0.15f32.to_bits(), 13.3f32.to_bits()]);
}

fn shown(sel: &crate::lower::Sel) -> String {
    sel.to_string()
}

/// M62/T62.5: a compound parses as its parts, lowers to them with a `*`
/// beside other parts dropped, and `select` orders the rules by the
/// core's specificity — (ids, classes, kinds) — with declaration order
/// breaking ties.
#[test]
fn compounds_parse_and_lower_in_specificity_order() {
    let s = lowered(
        "#card.wide { width: 10px; }\n#card { width: 20px; }\nbutton.primary { width: 30px; }\n\
         .primary { width: 40px; }\n*.row { width: 50px; }\n.value.pos { width: 60px; }\n\
         button#go { width: 70px; }",
    );
    let written: Vec<String> = s.base.iter().map(|r| shown(&r.selector)).collect();
    println!("as written: {written:?}");
    assert_eq!(written, ["#card.wide", "#card", "button.primary", ".primary", ".row", ".value.pos", "button#go"]);
    let keys: Vec<(String, u16)> =
        s.base.iter().map(|r| (shown(&r.selector), crate::lower::specificity(&r.selector))).collect();
    println!("keys: {keys:?}");
    let ordered: Vec<String> = s.select(None).expect("base").iter().map(|r| shown(&r.selector)).collect();
    println!("in order: {ordered:?}");
    assert_eq!(
        ordered,
        [".primary", ".row", "button.primary", ".value.pos", "#card", "button#go", "#card.wide"],
        "ascending (ids, classes, kinds), stable"
    );
}

/// **M62/T62.7a, T62.7b**: a state is a part of a compound, in the subject or a
/// step; it counts as a class in the order; v1 has eight, and every other
/// name the plan lists is refused saying when it comes, and a near miss
/// says what was meant.
#[test]
fn states_lower_as_classes_and_v1_has_eight() {
    let s = lowered(
        "#card:hovered .title { width: 1px; }\n.title { width: 2px; }\n:focus-visible { width: 3px; }\n\
         button:pressed:focused { width: 4px; }\n#card { width: 5px; }",
    );
    // The widget states (T62.7b) lower too, each a state part, and count
    // as classes as the input states do.
    let w = lowered(
        "#a:checked { width: 1px; }\n#b:unchecked { width: 1px; }\n#c:expanded .d { width: 1px; }\n\
         #e:collapsed { width: 1px; }",
    );
    let keys: Vec<u16> = w.base.iter().map(|r| crate::lower::specificity(&r.selector)).collect();
    assert_eq!(keys, [1056, 1056, 1088, 1056], "a widget state counts as a class");
    assert!(w.base.iter().all(|r| r.selector.has_state()));
    let ordered: Vec<(String, u16)> = s
        .select(None)
        .expect("base")
        .iter()
        .map(|r| (shown(&r.selector), crate::lower::specificity(&r.selector)))
        .collect();
    println!("in order: {ordered:?}");
    assert_eq!(
        ordered,
        [
            (".title".to_string(), 32),
            (":focus-visible".to_string(), 32),
            ("button:pressed:focused".to_string(), 65),
            ("#card".to_string(), 1024),
            ("#card:hovered .title".to_string(), 1088),
        ],
        "a state counts as a class, one per state"
    );
    let lone = s.base.iter().find(|r| shown(&r.selector) == ":focus-visible").expect("the lone state");
    assert_eq!(lone.selector.simple(), None, "a lone state is a compound, not a simple selector");
    assert!(lone.selector.has_state() && !s.base[1].selector.has_state());
    for (src, want) in [
        (".a:mixed { width: 1px; }", "`:mixed` is not in v1: no widget models a mixed state"),
        (".a:required { width: 1px; }", "`:required` is not in v1: no widget models it"),
        (".a:busy { width: 1px; }", "`:busy` is not in v1: no widget models it"),
        (".a:hover { width: 1px; }", "`:hover` is not a state; did you mean `:hovered`?"),
        ("#x:hovered > .a:focussed { width: 1px; }", "`:focussed` is not a state; did you mean `:focused`?"),
    ] {
        let errs = compile(src).expect_err(src);
        let shown: Vec<String> = errs.iter().map(|e| e.at("t.lss")).collect();
        println!("{shown:?}");
        assert!(shown.iter().any(|m| m.starts_with("t.lss:1:1:") && m.contains(want)), "{src}: {shown:?}");
    }
}

/// **`:selected` is a row's state, and its rule a row rule** — M64/T64.15
/// (`docs/lss-selectors-decision.md` §7): in the subject, beside no state
/// but `:hovered`, no state in a step, and colours only, by value or by
/// role. Each refusal names its reason at its own line and column: the
/// selector's for the shape, the declaration's for a property.
#[test]
fn t64_15_selected_is_a_row_rule_and_sets_colours_only() {
    let s = lowered(
        ".row:selected { background: #102030; color: $accent; border-color: #ffffff; }\n\
         .row:hovered:selected { background: #000000; }\n\
         #list > .row:selected { color: #ff0000; }\n",
    );
    for r in &s.base {
        println!("{} -> {:?}", shown(&r.selector), r.setters);
        assert!(r.selector.row_shaped() && r.selector.names_selected(), "{}: not a row rule", shown(&r.selector));
        assert_eq!(r.row_offender(), None, "{}: a colour counted as an offender", shown(&r.selector));
    }
    assert_eq!(s.base.len(), 3);
    assert_eq!(crate::lower::state_const("selected"), Some("SELECTED"));
    for (src, at, want) in [
        (".row:selected { width: 1px; }", "t.lss:1:17:", "sets `width`: a rule on a row's state may set only `background`, `color` and `border-color`"),
        (".row:selected {\n  color: #fff;\n  padding: 2px;\n}", "t.lss:3:3:", "sets `padding`"),
        (".row:selected .cell { color: #fff; }", "t.lss:1:1:", "`:selected` is a row's state, on a row template's root"),
        (".row:selected:pressed { color: #fff; }", "t.lss:1:1:", "beside no state but `:hovered`"),
        ("#list:hovered > .row:selected { color: #fff; }", "t.lss:1:1:", "no step of the selector names a state"),
    ] {
        let errs = compile(src).expect_err(src);
        let shown: Vec<String> = errs.iter().map(|e| e.at("t.lss")).collect();
        println!("{shown:?}");
        assert!(shown.iter().any(|m| m.starts_with(at) && m.contains(want)), "{src}: {shown:?}");
    }
    // `:hovered` alone keeps M62's meaning: any property, on any subject
    // (whether its subject is a row is the tree check's to say).
    let h = lowered(".row:hovered { width: 10px; }\n");
    assert!(h.base[0].selector.row_shaped() && h.base[0].row_offender() == Some("width"));
}

/// A compound with more than 31 parts of one class is refused: the
/// core's specificity packs each count into five bits.
#[test]
fn a_compound_past_the_part_count_is_refused() {
    let at = |n: usize| format!("{} {{ width: 1px; }}", ".c".repeat(n));
    assert!(compile(&at(31)).is_ok(), "31 classes fit");
    let errs = compile(&at(32)).expect_err("32 classes do not");
    let shown: Vec<String> = errs.iter().map(|e| e.at("t.lss")).collect();
    println!("{shown:?}");
    assert!(shown.iter().any(|m| m.starts_with("t.lss:1:1:") && m.contains("has 32 class parts")), "{shown:?}");
    // Across the steps too: the core counts every compound (T62.6).
    let steps = format!("{} .c {{ width: 1px; }}", ".c".repeat(31));
    assert!(compile(&steps).is_err(), "31 classes in a step and one in the subject are 32");
}

/// M62/T62.6: combinators parse into the subject and its steps, nearest
/// first, each with the combinator to its right; they lower with `*`
/// dropped beside other parts, and order by every compound's parts.
#[test]
fn combinators_parse_nearest_first_and_lower_in_order() {
    let (sheet, errs) = parse(".x > .y .z { width: 1px; }\n#card .row, #card>.row { width: 2px; }");
    assert!(errs.is_empty(), "{errs:?}");
    let Item::Rule(r) = &sheet.items[0] else { panic!() };
    let s = &r.selectors[0];
    assert_eq!(s.parts, [Part::Class("z".into())], "the subject is the rightmost compound");
    let steps: Vec<(Combinator, Vec<Part>)> = s.ancestors.iter().map(|a| (a.combinator, a.parts.clone())).collect();
    assert_eq!(
        steps,
        [(Combinator::Descendant, vec![Part::Class("y".into())]), (Combinator::Child, vec![Part::Class("x".into())])],
        "nearest first, each with the combinator written to its right"
    );
    assert_eq!(s.to_string(), ".x > .y .z");
    let Item::Rule(r) = &sheet.items[1] else { panic!() };
    assert_eq!(r.selectors[1].to_string(), "#card > .row", "`>` with no whitespace is a child step");
    let low = lowered("* > .a *.b { width: 1px; }\n.x > .y .z { width: 2px; }\n#card .row { width: 3px; }");
    let ordered: Vec<String> = low.select(None).expect("base").iter().map(|r| shown(&r.selector)).collect();
    println!("in order: {ordered:?}");
    assert_eq!(ordered, ["* > .a .b", ".x > .y .z", "#card .row"], "(0,2,0), (0,3,0), (1,1,0)");
    let nine = format!("{} > label {{ width: 1px; }}", ["*"; 9].join(" > "));
    let errs = compile(&nine).expect_err("nine steps");
    let shown: Vec<String> = errs.iter().map(|e| e.at("t.lss")).collect();
    println!("{shown:?}");
    assert!(shown.iter().any(|m| m.starts_with("t.lss:1:1:") && m.contains("has 9 combinators")), "{shown:?}");
    let eight = format!("{} > label {{ width: 1px; }}", ["*"; 8].join(" > "));
    assert!(compile(&eight).is_ok(), "eight steps are the limit, not past it");
}

#[test]
fn comma_lists_and_sheets_lower_in_declaration_order() {
    let s = lowered(
        "* { spacing: 5px; }\n#a, .b, label { font-size: 12px; }\n@sheet big { #a { font-size: 24px; } }",
    );
    let sels: Vec<String> = s.base.iter().map(|r| shown(&r.selector)).collect();
    assert_eq!(sels, ["*", "#a", ".b", "label"]);
    let big: Vec<&LRule> = s.select(Some("big")).expect("big");
    assert_eq!(big.len(), 5, "the four base rules, then the block's");
    // `select` puts them in the cascade's order (M62/T62.5): ascending
    // specificity, the block's `#a` after the base's.
    let order: Vec<String> = big.iter().map(|r| shown(&r.selector)).collect();
    assert_eq!(order, ["*", "label", ".b", "#a", "#a"]);
    assert_eq!(big[4].setters, vec![set("font_size", Val::F32(24.0))]);
    assert_eq!(s.select(None).expect("base").len(), 4);
    let err = s.select(Some("small")).expect_err("no such block");
    assert_eq!(err, "no `@sheet small`: the file has `big`");
}

/// `(what, source, the message must contain, line, col)`.
const REFUSED_LOWERING: &[(&str, &str, &str, u32, u32)] = &[
    ("unknown property", "#t {\n    colour: #ffffff;\n}", "unknown property `colour`; did you mean `color`?", 2, 5),
    ("css alias", "#t { gap: 4px; }", "unknown property `gap`; did you mean `spacing`?", 1, 6),
    // M62/T62.4: Lumen's rows, and a misspelt alias followed to its target.
    ("misspelt alias", "#t { background-colour: #fff000; }", "unknown property `background-colour`; did you mean `background`?", 1, 6),
    ("lumen's shadow", "#t { shadow: 4px; }", "unknown property `shadow`; did you mean `box-shadow`?", 1, 6),
    ("inset longhand", "#t { left: 4px; }", "unknown property `left`; v1 has no positioning", 1, 6),
    ("blend mode", "#t { mix-blend-mode: multiply; }", "unknown property `mix-blend-mode`; v1 has no blend mode", 1, 6),
    // M63/T63.2: `margin` is a property now, so a misspelling of it is
    // answered by the edit distance, not by the alias's "v1 has no margin".
    ("misspelt property", "#t { margn: 4px; }", "unknown property `margn`; did you mean `margin`?", 1, 6),
    ("margin fraction", "#t { margin: 4.5px; }", "`margin` takes one to four whole numbers of px from 0 to 255", 1, 14),
    ("margin too big", "#t { margin-left: 256px; }", "`margin-left` takes a whole number of px from 0 to 255", 1, 19),
    ("colour given px", "#t { color: 12px; }", "`color` takes a colour", 1, 13),
    ("length keyword", "#t { width: wide; }", "`width` takes a length", 1, 13),
    ("px without unit", "#t { font-size: 12; }", "`font-size` takes a length in px", 1, 17),
    ("number with unit", "#t { font-weight: 600px; }", "`font-weight` takes a weight from 1 to 1000", 1, 19),
    ("byte too big", "#t { border-width: 300px; }", "`border-width` takes a whole number of px", 1, 20),
    ("byte fraction", "#t { focus-ring: 1.5px; }", "`focus-ring` takes a whole number of px", 1, 18),
    // M82/T82.3: a table index has no unit, so a length is refused with
    // `Takes::Index`'s own description, as are a fraction and 256.
    ("index in px", "#t { background-fill: 1px; }", "`background-fill` takes a whole number from 0 to 255, no unit, like `1`", 1, 23),
    ("index fraction", "#t { background-fill: 1.5; }", "`background-fill` takes a whole number from 0 to 255", 1, 23),
    ("index too big", "#t { background-fill: 256; }", "`background-fill` takes a whole number from 0 to 255", 1, 23),
    // M86/T86.1: a duration is whole ms in tens, 0 to 2,550; refused, not
    // rounded, with `Takes::Millis`'s own description.
    ("ms not tens", "#t { transition-duration: 155ms; }", "`transition-duration` takes a duration in ms, a multiple of 10 from 0 to 2550, like `150ms`", 1, 27),
    ("ms too long", "#t { transition-duration: 2560ms; }", "`transition-duration` takes a duration in ms, a multiple of 10 from 0 to 2550", 1, 27),
    ("ms without unit", "#t { transition-duration: 150; }", "`transition-duration` takes a duration in ms", 1, 27),
    ("ms fraction", "#t { transition-duration: 150.5ms; }", "`transition-duration` takes a duration in ms", 1, 27),
    ("five edges", "#t { padding: 1px 2px 3px 4px 5px; }", "`padding` takes one to four lengths", 1, 15),
    // M91/T91.44, R-lss-5: the core repairs a negative edge at run time
    // (`style::ok_edge`), so the sheet is refused rather than not meaning
    // what it says. One negative among four is enough.
    // M91/T91.44, R-lss-6: one name in two `@tokens` blocks, as the parser
    // refuses it in one.
    ("token in two blocks", "@tokens { x: 1px; }\n@tokens { x: 2px; }\n#t { padding: $x; }", "token `$x` is defined twice (first at 1:11)", 2, 11),
    ("negative edge", "#t { padding: 4px -1px; }", "`padding` takes one to four lengths in px, none negative", 1, 15),
    // M62/T62.1: a longhand refuses a negative edge too, and takes one.
    ("negative longhand", "#t { padding-left: -2px; }", "`padding-left` takes a length in px, not negative", 1, 20),
    ("two-value longhand", "#t { padding-top: 1px 2px; }", "`padding-top` takes a length in px, not negative", 1, 19),
    // M95/T95.6, R-i-style-1: a negative font size or spacing, which the
    // core repairs (or the measurer cannot lay out), refused as a negative
    // padding is; a `calc()` that comes out negative too.
    ("negative font-size", "#t { font-size: -12px; }", "`font-size` takes a length in px, not negative", 1, 17),
    ("negative calc font-size", "#t { font-size: calc(12px - 20px); }", "`font-size` takes a length in px, not negative", 1, 17),
    ("negative spacing", "#t { spacing: -4px; }", "`spacing` takes a length in px, not negative", 1, 15),
    ("align", "#t { align: middle; }", "`align` takes `start`, `center`, `end` or `fill`", 1, 13),
    ("cursor", "#t { cursor: hand; }", "`cursor` takes `default`", 1, 14),
    ("bool", "#t { visible: yes; }", "`visible` takes `true` or `false`", 1, 15),
    ("fill zero", "#t { width: fill(0); }", "`width` takes a length", 1, 13),
    // M97/T97.24, R-k-core-style-lss-6 (Q13): numbers the core would clamp
    // or repair, refused as a negative padding edge is (R-lss-5).
    ("negative width", "#t { width: -10px; }", "`width` takes a length", 1, 13),
    ("negative fixed", "#t { height: fixed(-10px); }", "`height` takes a length", 1, 14),
    ("pressed-dim past 1", "#t { pressed-dim: 7; }", "`pressed-dim` takes a number from 0 to 1", 1, 19),
    ("negative hover-dim", "#t { hover-dim: -3; }", "`hover-dim` takes a number from 0 to 1", 1, 17),
    ("negative font-weight", "#t { font-weight: -400; }", "`font-weight` takes a weight from 1 to 1000", 1, 19),
    ("negative line-height", "#t { line-height: -2; }", "`line-height` takes a ratio of the font size from 0.0625 to 15.9375", 1, 19),
    ("string", "#t { color: \"red\"; }", "or a palette role like `$accent`, not `\"red\"`", 1, 13),
    ("percent", "#t { width: 50%; }", "`shrink`, not `50%`", 1, 13),
    ("unknown token", "@tokens { ink: #ffffff; }\n#t { color: $inkk; }", "unknown token `$inkk`; did you mean `$ink`?", 2, 13),
    ("role shadowed", "@tokens {\n    accent: #4d7cfeff;\n}", "`@tokens` name `accent` shadows the palette role `$accent`", 2, 5),
    ("role in a length", "#t { padding: $accent; }", "`$accent` is a palette role, which is a colour; `padding` takes", 1, 15),
    ("role in a list", "#t { padding: 1px $text; }", "`$text` is a palette role", 1, 15),
    ("token of the wrong type", "@tokens { gap: 6px; }\n#t { color: $gap; }", "not `$gap` (`$gap` is `6px`)", 2, 13),
    ("token names a token", "@tokens { a: 1px; b: $a; }", "token `$b`: a token's value cannot name another token", 1, 19),
    ("sheet name", "@sheet on-accent { }", "a sheet's name must be a Rust identifier", 1, 1),
    // M62/T62.3: what a theme's lowering refuses.
    // A theme of its own name must say what it starts from (2026-11-23);
    // one near a core name is probably that name misspelt.
    ("theme name", "@theme brand { accent: #000000; }", "`@theme brand`: a theme of its own name says what it starts from -- write `@theme brand extends <base>`, where the base is `light`, `dark`, `high-contrast` or a theme defined above it", 1, 1),
    ("theme name misspelt", "@theme drak { }", "`@theme drak`: did you mean `dark`? a theme of its own name", 1, 1),
    ("core theme extends", "@theme dark extends light { }", "`@theme dark extends light`: `dark` is a core palette's name, and a core theme starts from its own palette", 1, 21),
    ("unknown base", "@theme ocean extends drak { }", "`@theme ocean extends drak`: no theme `drak` to extend; did you mean `dark`?", 1, 22),
    ("unknown base near the file's", "@theme ocean extends dark { }\n@theme reef extends ocaen { }", "no theme `ocaen` to extend; did you mean `ocean`? a base is a core palette or a theme defined above it: `light`, `dark`, `high-contrast`, `ocean`", 2, 21),
    ("base below", "@theme reef extends ocean { }\n@theme ocean extends dark { }", "`@theme reef extends ocean`: `@theme ocean` is defined below it (at 2:1)", 1, 21),
    ("core-named base below", "@theme ocean extends dark { }\n@theme dark { }", "`@theme dark` is defined below it (at 2:1)", 1, 22),
    ("cycle", "@theme a extends b { }\n@theme b extends a { }", "`@theme a extends b`: `@theme b` is defined below it (at 2:1)", 1, 18),
    ("extends itself", "@theme a extends a { }", "`@theme a extends a`: a theme cannot extend itself", 1, 18),
    ("theme role", "@theme dark {\n    acent: #000000;\n}", "`acent` is not a palette role; did you mean `accent`?", 2, 5),
    ("theme role is a role", "@theme dark { focus: $accent; }", "`focus: $accent`: a theme's role is a colour, not another role", 1, 15),
    ("theme value", "@theme dark { page: 12px; }", "`page` takes a colour", 1, 15),
    ("theme gamut", "@theme dark { accent: oklch(0.7 0.4 150); }", "`accent`: `oklch(0.7 0.4 150)` is outside sRGB", 1, 15),
    // M62/T62.2: the colour functions' refusals, at the value.
    ("rgb two channels", "#t { color: rgb(255 0); }", "`color`: `rgb()` takes three channels and an optional alpha, not 2", 1, 13),
    ("rgb out of range", "#t { color: rgb(300 0 0); }", "`rgb()`'s red channel `300` is outside 0 to 255", 1, 13),
    ("alpha out of range", "#t { color: rgb(1 2 3 / 2); }", "`rgb()`'s alpha `2` is outside 0 to 1", 1, 13),
    ("hue in percent", "#t { color: oklch(0.5 0.1 50%); }", "`oklch()`'s hue is a bare number of degrees", 1, 13),
    ("unknown space", "#t { color: color(lab 1 2 3); }", "the colour spaces are `srgb`, `srgb-linear` and `display-p3`", 1, 13),
    ("mixed separators", "#t { color: rgba(1 2, 3, 4); }", "separate its values with spaces or with commas, not both", 1, 13),
    ("colour fn for a length", "#t { width: rgb(1 2 3); }", "`width` takes a length", 1, 13),
    ("two slashes", "#t { color: rgb(1 2 3 / 0.5 / 0.5); }", "one alpha after the `/`", 1, 13),
];

#[test]
fn every_value_refusal_is_an_error_naming_its_reason_at_the_value() {
    let mut failures = Vec::new();
    for &(what, src, want, line, col) in REFUSED_LOWERING {
        let errs = match compile(src) {
            Ok(s) => {
                failures.push(format!("{what}: compiled, to {s:?}"));
                continue;
            }
            Err(e) => e,
        };
        let shown: Vec<String> = errs.iter().map(|e| e.at("t.lss")).collect();
        println!("{what:>24}: {shown:?}");
        match errs.iter().find(|e| e.msg.contains(want)) {
            None => failures.push(format!("{what}: no error contains {want:?}; got {shown:?}")),
            Some(e) if (e.span.line, e.span.col) != (line, col) => {
                failures.push(format!("{what}: at {}:{}, want {line}:{col}", e.span.line, e.span.col))
            }
            Some(_) => {}
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} refusals wrong:\n{}",
        failures.len(),
        REFUSED_LOWERING.len(),
        failures.join("\n")
    );
}

// ---- M62/T62.0: Part A's gates, ignored until their task --------------
//
// `docs/plan-lss-selectors.md` §3, T62.0: each Part A task's gate, written
// before the task, committed ignored with its red. Each task removes its
// `#[ignore]` and must leave the gate green. Spelled with strings and the
// types that exist today, so each compiles before its task does.

/// T62.1: a padding longhand composes with the shorthand in declaration
/// order, as in CSS. (The cascade's half — the order resolving to
/// `(8, 8, 8, 20)` and `(8, 8, 8, 8)` — is the core's gate.)
#[test]
fn t62_1_padding_longhands_lower_in_declaration_order() {
    let s = compile("#a { padding: 8px; padding-left: 20px; }\n#b { padding-left: 20px; padding: 8px; }");
    let s = s.unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    let methods = |k: usize| s.base[k].setters.iter().map(|x| x.method).collect::<Vec<_>>();
    assert_eq!(methods(0), ["padding", "padding_left"]);
    assert_eq!(methods(1), ["padding_left", "padding"]);
}

/// T62.2: a colour function is a colour, evaluated at build time —
/// against known conversions: the sRGB primaries' OkLCh coordinates
/// (Björn Ottosson's, the reference CSS Color 4 cites), white and black,
/// both of `rgb()`'s spellings, and `color()`'s three spaces.
#[test]
fn t62_2_a_colour_function_lowers_to_a_colour() {
    let cases: &[(&str, [u8; 4])] = &[
        ("rgb(255 0 0)", [255, 0, 0, 255]),
        ("rgba(0, 0, 255, 50%)", [0, 0, 255, 128]),
        ("rgb(100% 50% 0% / 0.25)", [255, 128, 0, 64]),
        ("rgba(10, 20, 30)", [10, 20, 30, 255]),
        ("rgb(10 20 30 / 0)", [10, 20, 30, 0]),
        ("oklch(0.62796 0.25768 29.2339)", [255, 0, 0, 255]),
        ("oklch(0.86644 0.29483 142.4953)", [0, 255, 0, 255]),
        ("oklch(0.45201 0.31321 264.052)", [0, 0, 255, 255]),
        ("oklch(1 0 0)", [255, 255, 255, 255]),
        ("oklch(0% 0 0 / 50%)", [0, 0, 0, 128]),
        ("color(srgb 1 0.5 0)", [255, 128, 0, 255]),
        ("color(srgb-linear 0.5 0.5 0.5)", [188, 188, 188, 255]),
        ("color(display-p3 0.4 0.4 0.4 / 1)", [102, 102, 102, 255]),
    ];
    let mut wrong = Vec::new();
    for (f, want) in cases {
        let src = format!("#a {{ color: {f}; }}");
        match compile(&src) {
            Ok(s) => {
                let got = s.base[0].setters[0].value;
                println!("{f:>34} -> {got:?}");
                if got != Val::Color(*want) {
                    wrong.push(format!("{f}: {got:?}, want {want:?}"));
                }
            }
            Err(e) => wrong.push(format!("{f}: {:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>())),
        }
    }
    assert!(wrong.is_empty(), "{} of {} conversions wrong:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
    // Through a token, and printed back as written.
    let s = lowered("@tokens { brand: oklch(1 0 0); }\n#a { border-color: $brand; }");
    assert_eq!(s.base[0].setters[0].value, Val::Color([255, 255, 255, 255]));
    for src in ["#a { color: rgb(255 0 0 / 50%); }", "#a { color: rgba(0, 0, 255, 0.5); }"] {
        let printed = ok(src).to_string();
        assert_eq!(ok(&printed).to_string(), printed, "{src} does not round-trip");
        assert!(printed.contains(&src[12..src.len() - 3]), "{src} printed as {printed}");
    }
}

/// T62.2's gamut clamp: a colour outside sRGB is refused, naming the
/// nearest colour in it, and one that only rounds out is accepted.
#[test]
fn t62_2_a_colour_outside_srgb_is_refused_with_the_clamped_colour() {
    for (f, near) in [("oklch(0.7 0.4 150)", "#00"), ("color(display-p3 1 0 0)", "#ff0000")] {
        let e = compile(&format!("#a {{ color: {f}; }}")).expect_err(f);
        let shown: Vec<String> = e.iter().map(|e| e.at("t.lss")).collect();
        println!("{shown:?}");
        assert!(
            e.iter().any(|e| e.msg.contains("is outside sRGB") && e.msg.contains(&format!("is `{near}"))),
            "{f}: no gamut refusal naming `{near}..`: {shown:?}"
        );
        assert_eq!((e[0].span.line, e[0].span.col), (1, 13), "{f}: the refusal is not at the value");
    }
}

/// T62.3: `@theme` is a block of palette roles, not a refusal: each
/// role set to a colour, a colour function or a token, in order.
#[test]
fn t62_3_a_theme_block_is_accepted() {
    let r = compile("@theme dark { accent: #4d7cfeff; page: #101418ff; }");
    assert!(r.is_ok(), "{:?}", r.err().map(|e| e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    let s = lowered(
        "@tokens { brand: #123456; }\n\
         @theme high-contrast { accent: $brand; on-accent: rgb(255 255 255); }\n\
         @theme dark { accent: #4d7cfeff; page: #101418ff; }\n#a { color: $accent; }",
    );
    println!("{:?}", s.themes);
    assert_eq!(s.base.len(), 1, "a theme is not a rule");
    let hc = s.theme("high-contrast").expect("high-contrast");
    assert_eq!(hc.roles, [(Role::Accent, [0x12, 0x34, 0x56, 0xff]), (Role::OnAccent, [255, 255, 255, 255])]);
    let dark = s.theme("dark").expect("dark");
    assert_eq!(dark.roles, [(Role::Accent, [0x4d, 0x7c, 0xfe, 0xff]), (Role::Page, [0x10, 0x14, 0x18, 0xff])]);
    assert_eq!(s.theme("light").expect_err("none"), "no `@theme light`: the file has `high-contrast`, `dark`");
    // Printed back as written.
    let printed = ok("@theme dark { accent: #4d7cfeff; }").to_string();
    assert_eq!(ok(&printed).to_string(), printed);
    assert!(printed.starts_with("@theme dark {"), "{printed}");
}

/// T62.3's addendum (2026-11-23): a theme of the program's own name
/// extends a core palette or a theme above it, and lowers to its chain's
/// core base with every role up the chain flattened, farthest first. A
/// base the file defines is the file's theme, not the core palette of
/// that name.
#[test]
fn t62_3_a_theme_of_its_own_name_extends_a_base() {
    let src = "@theme dark { accent: #111111; page: #222222; }\n\
               @theme ocean extends dark { accent: #333333; }\n\
               @theme deep_2 extends ocean { muted: #444444; }\n\
               @theme paper extends light { }\n\
               @theme hc-2 extends high-contrast { focus: #555555; }";
    let s = lowered(src);
    for t in &s.themes {
        println!("{}: base {:?}, extends {:?}, roles {:?}", t.name, t.base, t.extends, t.roles);
    }
    let c = |v: u8| [v, v, v, 0xff];
    let dark = s.theme("dark").expect("dark");
    assert_eq!((dark.base, &dark.extends), (Base::Dark, &None));
    let ocean = s.theme("ocean").expect("ocean");
    assert_eq!((ocean.base, ocean.extends.as_deref()), (Base::Dark, Some("dark")), "ocean extends the file's dark");
    assert_eq!(ocean.roles, [(Role::Accent, c(0x11)), (Role::Page, c(0x22)), (Role::Accent, c(0x33))]);
    let deep = s.theme("deep_2").expect("deep_2");
    assert_eq!((deep.base, deep.extends.as_deref()), (Base::Dark, Some("ocean")), "a chain keeps its core base");
    assert_eq!(
        deep.roles,
        [(Role::Accent, c(0x11)), (Role::Page, c(0x22)), (Role::Accent, c(0x33)), (Role::Muted, c(0x44))],
        "the chain, flattened farthest first"
    );
    let paper = s.theme("paper").expect("paper");
    assert_eq!((paper.base, &paper.extends, paper.roles.len()), (Base::Light, &None, 0), "a core base directly");
    let hc = s.theme("hc-2").expect("hc-2");
    assert_eq!((hc.base, hc.roles.as_slice()), (Base::HighContrast, &[(Role::Focus, c(0x55))][..]));
    // Asking for a theme the file lacks names the ones it has.
    assert_eq!(
        s.theme("brand").expect_err("none"),
        "no `@theme brand`: the file has `dark`, `ocean`, `deep_2`, `paper`, `hc-2`"
    );
    // Without a file's `dark`, `extends dark` is the core palette.
    let core = lowered("@theme ocean extends dark { accent: #333333; }");
    let ocean = core.theme("ocean").expect("ocean");
    assert_eq!((ocean.base, &ocean.extends, ocean.roles.as_slice()), (Base::Dark, &None, &[(Role::Accent, c(0x33))][..]));
    // Printed back as written.
    let printed = ok(src).to_string();
    println!("{printed}");
    assert_eq!(ok(&printed).to_string(), printed);
    assert!(printed.contains("@theme deep_2 extends ocean {"), "{printed}");
}

/// A base whose own block was refused is not refused again under every
/// theme that extends it: one mistake, one error.
#[test]
fn a_refused_base_is_reported_once() {
    let errs = compile("@theme ocean extends dark { acent: #000000; }\n@theme deep extends ocean { }")
        .expect_err("a bad role");
    let shown: Vec<String> = errs.iter().map(|e| e.at("t.lss")).collect();
    println!("{shown:?}");
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(shown[0].contains("`acent` is not a palette role"), "{shown:?}");
}

/// `THEMES` is `Base`'s names, in order: the names did-you-mean offers are
/// the palettes a theme can start from.
#[test]
fn themes_are_the_bases_names() {
    assert_eq!(Base::ALL.map(Base::name), THEMES);
    for b in Base::ALL {
        assert_eq!(Base::from_name(b.name()), Some(b));
    }
}

/// T62.4: a misspelt alias is followed to the property it names, and
/// the properties an alias points at still parse.
#[test]
fn t62_4_a_misspelt_alias_suggests_the_property() {
    let e = compile("#t { background-colour: #ffffff; }").expect_err("an unknown property");
    let shown: Vec<String> = e.iter().map(|e| e.at("t.lss")).collect();
    println!("{shown:?}");
    assert!(
        e.iter().any(|e| e.msg.contains("did you mean `background`?")),
        "no suggestion of `background`: {shown:?}"
    );
    // The accepting direction: the real spellings parse, `box-shadow`
    // first, because Lumen's table has it the other way round.
    let s = lowered("#t { border-radius: 4px; box-shadow: 12px; background: #ffffff; spacing: 2px; }");
    assert_eq!(
        s.base[0].setters.iter().map(|x| x.method).collect::<Vec<_>>(),
        ["radius", "box_shadow", "background", "spacing"]
    );
}

// Ported from Lumen's `properties.rs` (M62/T62.4, `docs/plan-lss-selectors.md`
// §6 item 3): the alias table points only at real properties, and never
// shadows one. M63 adds `margin` and `opacity`; the second test is what
// makes it delete their rows.

/// Every `Use` alias names a real property, or the hint sends the author
/// somewhere that is refused too.
#[test]
fn every_alias_targets_a_known_property() {
    use crate::lower::{Alias, ALIASES};
    let mut checked = 0;
    for (alias, a) in ALIASES {
        if let Alias::Use(p) = a {
            checked += 1;
            assert!(PROPERTIES.iter().any(|q| q.name == *p), "`{alias}` suggests `{p}`, which is not a property");
        }
    }
    println!("{checked} of {} aliases name a property", ALIASES.len());
    assert!(checked >= 4, "setup: only {checked} `Use` aliases were checked");
}

/// No alias is a real property: a row left behind when the property lands
/// would refuse a declaration that works.
#[test]
fn no_alias_shadows_a_real_property() {
    use crate::lower::ALIASES;
    for (alias, _) in ALIASES {
        assert!(
            !PROPERTIES.iter().any(|p| p.name == *alias),
            "`{alias}` is a real property now -- remove it from ALIASES"
        );
    }
    println!("{} aliases, none a property", ALIASES.len());
}

/// **What stays Lumen's alone is refused with its reason** — M64/T64.16.
/// `docs/plan-lss-parity.md` §7 (and Q2 for the layout axes) says each of
/// these is a named compile error that says why; until T64.16 every one
/// but `inset` and `blend-mode` answered "unknown property" and nothing
/// more. Each must name the property and its reason at the declaration.
#[test]
fn what_stays_lumens_is_refused_with_its_reason() {
    let rows: &[(&str, &str)] = &[
        ("display: flex", "no layout axis as style"),
        ("flex-direction: row", "no layout axis as style"),
        ("flex-wrap: wrap", "no layout axis as style"),
        ("grid-template-columns: 1px", "`#[widget(row)]`"),
        ("grid-row: 1", "no layout axis as style"),
        ("grid-column: 1", "no layout axis as style"),
        ("align-items: center", "did you mean `align`?"),
        ("position: absolute", "v1 has no positioning"),
        ("z-index: 1", "paint order is tree order"),
        ("flex-grow: 1", "`width: fill(2)`"),
        ("flex-shrink: 1", "nothing shrinks"),
        ("flex-basis: 1px", "`width` or `height`"),
        ("transform: none", "no offscreen layer"),
        ("filter: none", "no offscreen layer"),
        ("backdrop-filter: none", "the `Glass` widget"),
        ("font-family: x", "one font family"),
        ("font-style: italic", "one font family"),
        ("letter-spacing: 1px", "one font family"),
        ("font-feature-settings: x", "one font family"),
        ("border-top: 1px", "one border for all four sides"),
        ("border-left: 1px", "one border for all four sides"),
        ("transition: x", "`transition-duration` alone"),
        ("animation: x", "nothing animates"),
    ];
    let mut failures = Vec::new();
    for &(decl, why) in rows {
        let name = decl.split(':').next().unwrap();
        let src = format!("#t {{ {decl}; }}");
        let msgs: Vec<String> = match compile(&src) {
            Ok(_) => vec!["accepted".to_string()],
            Err(errs) => errs.iter().map(|e| e.at("t.lss")).collect(),
        };
        let want = format!("t.lss:1:6: unknown property `{name}`; ");
        if !msgs.iter().any(|m| m.starts_with(&want) && m.contains(why)) {
            failures.push(format!("{decl}: want {want:?}..{why:?}, got {msgs:?}"));
        }
    }
    println!("{} of {} refused with their reason", rows.len() - failures.len(), rows.len());
    assert!(failures.is_empty(), "{} refused without their reason:\n{}", failures.len(), failures.join("\n"));
}

// ---- M63/T63.0: the `.lss` gates, ignored until their task -------------
//
// `docs/plan-style-capabilities.md` §8.4 item 21, following M62's T62.0:
// each task's `.lss` gate, written before the task and committed ignored
// with its red. Each task removes its `#[ignore]` and must leave the gate
// green; a task that settles a name differently (a setter, a value form)
// edits the gate in the same commit and says why. The layout, paint and
// damage gates need setters that do not exist yet, so they are each
// task's own. T63.5 has none (§8.3 item 18: recommended dropped).

/// The methods each rule lowered to, in order — or every error, shown.
fn t63_methods(src: &str) -> Vec<Vec<&'static str>> {
    let s = compile(src).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    s.base.iter().map(|r| r.setters.iter().map(|x| x.method).collect()).collect()
}

/// A refusal of `src` that names the value, not the property: an
/// "unknown property" (an alias's "v1 has no …" hint included) is the
/// property not existing yet, which is not the refusal the gate asks for.
fn t63_refused_for_its_value(src: &str) {
    let e = compile(src).expect_err(src);
    let shown: Vec<String> = e.iter().map(|e| e.at("t.lss")).collect();
    println!("{src}: {shown:?}");
    assert!(
        !e.iter().any(|e| e.msg.contains("unknown property")),
        "{src}: refused because the property does not exist, not for its value: {shown:?}"
    );
}

/// T63.1: the four size limits and the aspect ratio lower to their
/// setters, and a negative limit is refused at build time.
///
/// **The ratio's grammar, pinned** (`docs/plan-style-capabilities.md` §8.3
/// item 14): CSS's `16 / 9`, a bare number, or `auto`, so the parser takes
/// `/` outside a function too; the two spellings of one ratio lower to one
/// value. `none` is a limit's "no limit", and `0px` is refused because the
/// core would read it as that (`fulgurite::style::Limits`).
#[test]
fn t63_1_size_limits_and_aspect_ratio_lower() {
    let m = t63_methods(
        "#a { min-width: 40px; max-width: 200px; min-height: 10px; max-height: 80px; aspect-ratio: 1.5; }",
    );
    assert_eq!(m[0], ["min_width", "max_width", "min_height", "max_height", "aspect_ratio"]);
    t63_refused_for_its_value("#a { min-width: -4px; }");
    let s = compile("#a { aspect-ratio: 16 / 9; }\n#b { aspect-ratio: 1.7777778; }\n#c { aspect-ratio: auto; }\n#d { max-width: none; }")
        .unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    let v: Vec<Val> = s.base.iter().map(|r| r.setters[0].value).collect();
    println!("16 / 9, 1.7777778, auto, none: {v:?}");
    assert_eq!(v[0], v[1], "`16 / 9` and its decimal lower to different ratios");
    assert_eq!(v[2], Val::F32(0.0), "`auto` is not the setter's no-ratio");
    assert_eq!(v[3], Val::F32(0.0), "`none` is not the setter's no-limit");
    for src in [
        "#a { max-width: 0px; }",
        "#a { max-width: 10.5px; }",
        "#a { max-width: 70000px; }",
        "#a { aspect-ratio: 0; }",
        "#a { aspect-ratio: 16 / 0; }",
        "#a { aspect-ratio: 16 9; }",
        "#a { aspect-ratio: 1000; }",
        "#a { width: 16 / 9; }",
    ] {
        t63_refused_for_its_value(src);
    }
}

/// T63.2: `margin` and its longhands lower in declaration order, in
/// T62.1's shape, and a negative margin is refused at build time (§2.2).
#[test]
fn t63_2_margin_and_its_longhands_lower_in_declaration_order() {
    let m = t63_methods(
        "#a { margin: 4px 8px; margin-left: 2px; }\n\
         #b { margin-top: 1px; margin-right: 2px; margin-bottom: 3px; margin-left: 4px; }",
    );
    assert_eq!(m[0], ["margin", "margin_left"]);
    assert_eq!(m[1], ["margin_top", "margin_right", "margin_bottom", "margin_left"]);
    t63_refused_for_its_value("#a { margin: -4px; }");
    t63_refused_for_its_value("#a { margin-top: -1px; }");
}

/// T63.3: `text-align` takes `start`, `center` and `end`, and refuses a
/// keyword it does not have.
#[test]
fn t63_3_text_align_lowers() {
    let m = t63_methods("#a { text-align: start; }\n#b { text-align: center; }\n#c { text-align: end; }");
    assert_eq!(m, [["text_align"], ["text_align"], ["text_align"]]);
    t63_refused_for_its_value("#a { text-align: justify; }");
}

/// T63.4: `opacity` takes a number from 0 to 1 or a percentage, the two
/// spellings lowering to one value, and refuses one outside the range.
#[test]
fn t63_4_opacity_lowers() {
    let s = compile("#a { opacity: 0.5; }\n#b { opacity: 50%; }")
        .unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    assert_eq!(s.base[0].setters[0].method, "opacity");
    assert_eq!(s.base[0].setters[0].value, s.base[1].setters[0].value, "0.5 and 50% differ");
    t63_refused_for_its_value("#a { opacity: 1.5; }");
}

/// T64.9: `justify-content` takes the six keywords the core has, and
/// `row-gap` whole px from 0 to 254; `column-gap` is an alias of
/// `spacing`, the gap along a line, so one property has one spelling.
#[test]
fn t64_9_justify_content_and_row_gap_lower() {
    use crate::lower::{Justify, Val};
    let src: String = Justify::ALL.iter().map(|j| format!("#a {{ justify-content: {}; }}\n", j.keyword())).collect();
    let s = compile(&src).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    let got: Vec<Val> = s.base.iter().map(|r| r.setters[0].value).collect();
    let want: Vec<Val> = Justify::ALL.iter().map(|j| Val::Justify(*j)).collect();
    assert_eq!(got, want);
    let m = t63_methods("#a { row-gap: 0px; }\n#b { row-gap: 254px; }");
    assert_eq!(m, [["line_gap"], ["line_gap"]]);
    for src in [
        "#a { justify-content: left; }",
        "#a { justify-content: flex-start; }",
        "#a { justify-content: stretch; }",
        "#a { row-gap: -1px; }",
        "#a { row-gap: 2.5px; }",
        "#a { row-gap: 255px; }",
        "#a { row-gap: 12; }",
    ] {
        t63_refused_for_its_value(src);
    }
    let e = compile("#a { column-gap: 4px; }").expect_err("column-gap is an alias");
    assert!(e.iter().any(|e| e.msg.contains("did you mean `spacing`?")), "{:?}", e.iter().map(|e| &e.msg).collect::<Vec<_>>());
}

/// T64.11: `overflow` takes CSS's `visible` and `clip`, and refuses the
/// keywords whose meaning here would differ (`hidden`, `scroll`, `auto`),
/// and `text-overflow`'s `ellipsis`.
#[test]
fn t64_11_overflow_lowers() {
    use crate::lower::{Overflow, Val};
    let s = compile("#a { overflow: visible; }\n#b { overflow: clip; }")
        .unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    let got: Vec<(&str, Val)> = s.base.iter().map(|r| (r.setters[0].method, r.setters[0].value)).collect();
    assert_eq!(got, [("box_overflow", Val::Overflow(Overflow::Visible)), ("box_overflow", Val::Overflow(Overflow::Clip))]);
    for src in ["#a { overflow: hidden; }", "#a { overflow: scroll; }", "#a { overflow: auto; }", "#a { overflow: ellipsis; }"] {
        t63_refused_for_its_value(src);
    }
}

/// T64.12: `text-decoration` takes CSS's three line keywords and refuses
/// the rest of CSS's shorthand for its value; `selection-color` is refused
/// with the palette hint; and `@theme` sets the new `selection` role.
#[test]
fn t64_12_text_decoration_and_the_selection_role_lower() {
    use crate::lower::{TextDecoration, Val};
    let src: String =
        TextDecoration::ALL.iter().map(|d| format!("#a {{ text-decoration: {}; }}\n", d.keyword())).collect();
    let s = compile(&src).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    let got: Vec<(&str, Val)> = s.base.iter().map(|r| (r.setters[0].method, r.setters[0].value)).collect();
    let want: Vec<(&str, Val)> = TextDecoration::ALL.iter().map(|d| ("text_decoration", Val::TextDecoration(*d))).collect();
    assert_eq!(got, want);
    for src in ["#a { text-decoration: overline; }", "#a { text-decoration: blink; }", "#a { text-decoration: underline red; }"] {
        t63_refused_for_its_value(src);
    }
    let e = compile("#a { selection-color: #ff0000; }").expect_err("selection-color is a palette role");
    let msgs: Vec<&String> = e.iter().map(|e| &e.msg).collect();
    println!("selection-color: {msgs:?}");
    assert!(e.iter().any(|e| e.msg.contains("set `selection` in an `@theme` block")), "{msgs:?}");
    let s = compile("@theme light { selection: #2f6bff40; }").unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    println!("@theme light: {:?}", s.themes);
    assert!(format!("{:?}", s.themes).contains("Selection"), "the theme did not set the selection role: {:?}", s.themes);
}

/// T63.6: `box-shadow` takes an offset, a blur and a colour, negative
/// offsets included, and today's one-length form still lowers (as the
/// blur; `t62_4_a_misspelt_alias_suggests_the_property` holds it as
/// `shadow`).
///
/// **Every form writes the whole shadow** (`lower::ALSO`; M100/T100.32
/// made the short forms whole): the full form the blur through the row's
/// `shadow`, then
/// `shadow_offset` and `shadow_color` (the default when none is written).
/// The one length and `none` are one `box_shadow`, which writes the blur,
/// the drop (0.35 × the blur below the box, as a sheet written before T63.6
/// drew) and the default colour. CSS's fourth length, the
/// spread, is refused by name, and so is an offset the core cannot store.
#[test]
fn t63_6_box_shadow_takes_an_offset_and_a_colour() {
    use crate::lower::Val;
    let m = t63_methods(
        "#a { box-shadow: 0px 4px 8px rgb(0 0 0 / 30%); }\n\
         #b { box-shadow: -2px -2px 6px #000000; }\n\
         #c { box-shadow: 12px; }\n\
         #d { box-shadow: 3px 5px 7px; }\n\
         #e { box-shadow: none; }",
    );
    println!("box-shadow lowers to {m:?}");
    let full = ["shadow", "shadow_offset", "shadow_color"];
    let drop = ["box_shadow"];
    assert_eq!(m, [&full[..], &full[..], &drop[..], &full[..], &drop[..]]);
    let s = compile("#a { box-shadow: -2px 4px 8px rgb(0 0 0 / 30%); }").expect("compiles");
    let v: Vec<Val> = s.base[0].setters.iter().map(|x| x.value).collect();
    println!("values {v:?}");
    assert_eq!(v, [Val::F32(8.0), Val::Pair(-2.0, 4.0), Val::Color([0, 0, 0, 77])], "the terms went to the wrong setters");
    for (src, says) in [
        ("#a { box-shadow: 0px 4px 8px 2px #000000; }", "takes no spread"),
        ("#a { box-shadow: 0.5px 4px 8px #000000; }", "whole px from -127 to 127"),
        ("#a { box-shadow: 0px 128px 8px #000000; }", "whole px from -127 to 127"),
        ("#a { box-shadow: 0px 4px -8px #000000; }", "not negative"),
        ("#a { box-shadow: 0px 4px; }", "takes a blur in px"),
        ("#a { box-shadow: inset 0px 4px 8px #000000; }", "no `inset`"),
        ("#a { box-shadow: 0px 4px 8px $accent; }", "palette role"),
        ("#a { box-shadow: 0px 4px 8px 2px; }", "takes no spread"),
    ] {
        t63_refused_for_its_value(src);
        let e = compile(src).expect_err(src);
        assert!(e.iter().any(|e| e.msg.contains(says)), "{src}: refused, but not saying {says:?}: {:?}", e.iter().map(|e| &e.msg).collect::<Vec<_>>());
    }
}

/// The refusal half of the `t63_*` gates, both ways, so it is not
/// vacuous while they are ignored: a negative padding is refused for its
/// value and passes; a property that does not exist fails it, with or
/// without an alias's hint.
#[test]
fn t63_the_refusal_check_tells_a_value_from_a_missing_property() {
    t63_refused_for_its_value("#a { padding: -4px; }");
    for src in ["#a { no-such-property: 1px; }", "#a { mix-blend-mode: 1px; }"] {
        let caught = std::panic::catch_unwind(|| t63_refused_for_its_value(src));
        assert!(caught.is_err(), "{src}: a missing property passed as a refused value");
    }
}

// ---- M64/T64.0: the `.lss` gates, ignored until their task -------------
//
// `docs/plan-lss-parity.md` §3, T64.0, following M63's T63.0: each M64a
// task's `.lss` gate, written before the task and committed ignored with
// its red. Each task removes its `#[ignore]` and must leave the gate
// green; a task that settles a spelling differently edits the gate in the
// same commit and says why. Each gate's refusal half goes through
// `t64_refused_for_its_reason`, which is M63's check (`t63_refused_for_its_value`)
// plus one more: the refusal must not be the "not in v1" refusal the
// syntax meets today, or a gate whose syntax was never built would pass
// its refusal half on that refusal. The rendered and cascaded halves (a
// palette change reaching a frame, a breakpoint restyling, a class
// toggling) need machinery that does not exist yet, so they are each
// task's own.

/// The refusal half of the `t64_*` gates: `src` is refused, for a reason
/// that is neither a missing property (M63's check) nor any of `today`,
/// the refusals the syntax meets before its task.
fn t64_refused_for_its_reason(src: &str, today: &[&str]) {
    t63_refused_for_its_value(src);
    let e = compile(src).expect_err(src);
    let shown: Vec<String> = e.iter().map(|e| e.at("t.lss")).collect();
    for t in today {
        assert!(!e.iter().any(|e| e.msg.contains(t)), "{src}: refused with today's {t:?}, not for its own reason: {shown:?}");
    }
}

/// The lowered rules as `(selector, setters)`, without spans: what a
/// nested sheet and its written-out twin must agree on.
fn t64_rules(src: &str) -> Vec<(String, Vec<Setter>)> {
    let s = compile(src).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    s.base.iter().map(|r| (shown(&r.selector), r.setters.clone())).collect()
}

/// T64.2: a nested rule desugars to the compounds and chains M62 lowers —
/// `&` joins its compound to the parent's, a bare selector is a
/// descendant step, `>` a child step — in the same rules and the same
/// order as the sheet written out. `&` at the top level is refused.
#[test]
fn t64_2_a_nested_rule_lowers_as_its_written_out_sheet() {
    let nested = "#card { color: #111111; &:hovered { color: #222222; } .title { font-size: 20px; } > .icon { width: 12px; } }";
    let flat = "#card { color: #111111; }\n#card:hovered { color: #222222; }\n#card .title { font-size: 20px; }\n#card > .icon { width: 12px; }";
    let (n, f) = (t64_rules(nested), t64_rules(flat));
    println!("nested {n:?}\nflat   {f:?}");
    for (i, (a, b)) in n.iter().zip(&f).enumerate() {
        assert_eq!(a, b, "rule {i}: the nested sheet lowers to {:?}, its written-out twin to {:?}", a.0, b.0);
    }
    assert_eq!(n, f, "the nested sheet lowers to other rules than its written-out twin");
    // Inside `@sheet` too.
    let s = compile(&format!("@sheet loud {{ {nested} }}")).expect("a nested rule inside @sheet");
    assert_eq!(s.blocks[0].rules.len(), f.len(), "@sheet's nested rules");
    t64_refused_for_its_reason("&:hovered { color: #000000; }", &["nested rule `&`"]);
    // Today's top-level refusal is the parser's "expected a selector";
    // the task's says why.
    let e = compile("&:hovered { color: #000000; }").expect_err("a top-level `&`");
    assert!(e.iter().any(|e| e.msg.contains("`&`") && e.msg.contains("top level")), "{:?}", e.iter().map(|e| &e.msg).collect::<Vec<_>>());
}

/// T64.2, the forms beyond the gate's: `&` glued to more than a state,
/// `&` followed by a combinator, comma lists on both sides (parent-major,
/// as CSS's `:is()` expansion writes them out), two levels, a parent with
/// no declarations of its own, and a declaration after a nested rule.
#[test]
fn t64_2_every_nested_form_lowers_as_written_out() {
    let nested = "#card, .x { &.wide:hovered { color: #111111; } & > .title, .y { width: 4px; } \
                  .row { > .z { height: 2px; } &:pressed .z { spacing: 1px; } } font-size: 9px; }\n\
                  .bare { .only { width: 1px; } }";
    let flat = "#card, .x { font-size: 9px; }\n\
                #card.wide:hovered, .x.wide:hovered { color: #111111; }\n\
                #card > .title, #card .y, .x > .title, .x .y { width: 4px; }\n\
                #card .row > .z, .x .row > .z { height: 2px; }\n\
                #card .row:pressed .z, .x .row:pressed .z { spacing: 1px; }\n\
                .bare .only { width: 1px; }";
    let (n, f) = (t64_rules(nested), t64_rules(flat));
    println!("nested {n:?}\nflat   {f:?}");
    assert_eq!(n.len(), 13, "setup: the written-out sheet is thirteen rules");
    for (i, (a, b)) in n.iter().zip(&f).enumerate() {
        assert_eq!(a, b, "rule {i}: nested lowers to {:?}, written out to {:?}", a.0, b.0);
    }
    assert_eq!(n, f);
}

/// T64.2's two bounds, both ways: eight levels of nesting parse and nine
/// do not; a nested rule may stand for 256 selectors and not 257.
#[test]
fn t64_2_nesting_bounds_hold_both_ways() {
    let deep = |levels: usize| {
        let names: Vec<String> = (0..=levels).map(|i| format!("#n{i}")).collect();
        format!("{} {{ color: #000000; {}", names.join(" { "), "} ".repeat(levels + 1))
    };
    let eight = t64_rules(&deep(8));
    println!("eight deep: {:?}", eight[0].0);
    assert_eq!(eight.len(), 1, "eight deep is one rule");
    assert_eq!(eight[0].0, (0..=8).map(|i| format!("#n{i}")).collect::<Vec<_>>().join(" "));
    let e = compile(&deep(9)).expect_err("nine deep");
    assert!(e.iter().any(|e| e.msg.contains("nest at most 8 deep")), "{:?}", e.iter().map(|e| &e.msg).collect::<Vec<_>>());
    // 16 × 16 = 256 selectors, and 16 × 17 one more.
    let list = |n: usize| (0..n).map(|i| format!(".c{i}")).collect::<Vec<_>>().join(", ");
    let ok = compile(&format!("{} {{ {} {{ width: 1px; }} }}", list(16), list(16))).expect("256 joined selectors");
    println!("16 x 16: {} rules", ok.base.len());
    assert_eq!(ok.base.len(), 256);
    let e = compile(&format!("{} {{ {} {{ width: 1px; }} }}", list(16), list(17))).expect_err("272");
    assert!(e.iter().any(|e| e.msg.contains("stands for 272 selectors")), "{:?}", e.iter().map(|e| &e.msg).collect::<Vec<_>>());
}

/// T64.3: `calc()` over px, ms and tokens with CSS's precedence, evaluated
/// when the sheet is lowered; `s` beside `ms`. Mixing units, and a `%` of
/// a length, are refused for their value.
#[test]
fn t64_3_calc_lowers_with_css_precedence_and_seconds_are_milliseconds() {
    let s = compile("@tokens { gap: 4px; }\n#a { font-size: calc(2px + 3 * 4px); spacing: calc($gap * 2); }\n#b { transition-duration: 0.15s; }")
        .unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    let v: Vec<Val> = s.base[0].setters.iter().map(|x| x.value).collect();
    println!("calc(2px + 3 * 4px), calc($gap * 2): {v:?}; 0.15s: {:?}", s.base[1].setters[0].value);
    assert_eq!(v, [Val::F32(14.0), Val::F32(8.0)], "`calc` did not follow CSS's precedence");
    assert_eq!(s.base[1].setters[0].value, Val::Millis(150), "`0.15s` is not `150ms`");
    for src in ["#a { font-size: calc(1px + 1ms); }", "#a { font-size: calc(50%); }", "#a { font-size: calc(1px / 0); }"] {
        t64_refused_for_its_reason(src, &["unexpected `+`", "unexpected `/`", "not `calc("]);
    }
}

/// T64.3, beyond the gate: parentheses and a nested `calc`, a token whose
/// value is itself a `calc`, `s` and `turn` converted inside one, the
/// duration forms a property takes, a `calc` inside a function and a list,
/// the print round trip, and each refusal by its reason.
#[test]
fn t64_3_every_calc_form_and_refusal() {
    let s = lowered(
        "@tokens { gap: calc(2px * 2); n: 3; }\n\
         #a { width: calc((1px + 2px) * 3); height: fixed(calc(10px - 2px / 4)); spacing: calc(calc(1px + 1px) * $n); }\n\
         #b { padding: calc($gap / 2) 4px; font-weight: calc(300 + 2 * 150); }\n\
         #c { transition-duration: calc(0.1s + 50ms); }\n\
         #d { transition-duration: 1.5s; }\n\
         #e { border-radius: calc(-2px - -3px); }",
    );
    let v: Vec<Vec<Val>> = s.base.iter().map(|r| r.setters.iter().map(|x| x.value).collect()).collect();
    println!("{v:?}");
    assert_eq!(
        v,
        [
            vec![Val::Length(Length::Fixed(9.0)), Val::Length(Length::Fixed(9.5)), Val::F32(6.0)],
            vec![Val::Edges(Edges { left: 4.0, right: 4.0, top: 2.0, bottom: 2.0 }), Val::F32(600.0)],
            vec![Val::Millis(150)],
            vec![Val::Millis(1500)],
            vec![Val::F32(1.0)],
        ]
    );
    // Printed and parsed back, a `calc` is the same tree.
    let src = "#a { width: calc((1px + 2px) * 3 - $x / (4 + 1)); }";
    let (sheet, errs) = parse(src);
    assert!(errs.is_empty(), "{errs:?}");
    let printed = sheet.to_string();
    println!("{printed}");
    let again = parse(&printed);
    assert!(again.1.is_empty(), "{:?}", again.1);
    let calc_of = |s: &crate::ast::Stylesheet| match &s.items[0] {
        Item::Rule(r) => r.declarations[0].value.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(calc_of(&again.0), calc_of(&sheet), "a calc does not round-trip: {printed}");
    assert_eq!(again.0.to_string(), printed);
    for (src, says) in [
        ("#a { width: calc(2px * 3px); }", "multiplies a length by a length"),
        ("#a { width: calc(2px / 1px); }", "divides by a length"),
        ("#a { width: calc(1px + 1deg); }", "joins a length and an angle"),
        ("#a { width: calc(1 + 1turn); }", "joins a number and an angle"),
        ("#a { width: calc($accent * 2); }", "palette role `$accent`"),
        ("@tokens { c: #ffffff; }\n#a { width: calc($c * 2); }", "names `$c`, which is `#ffffffff`"),
        ("#a { width: calc($nope * 2); }", "unknown token `$nope`"),
        ("#a { width: calc(1px + ); }", "expected a number or a `$token` in `calc(..)`"),
        ("#a { width: calc(1px 2px); }", "expected an operator or `)` in `calc(..)`"),
        ("#a { width: calc(1em); }", "unknown unit in `1em`"),
        ("#a { transition-duration: 0.0155s; }", "a multiple of 10"),
        ("#a { transition-duration: calc(1ms + 1ms); }", "a multiple of 10"),
        ("#a { font-size: 90deg; }", "takes a length in px"),
    ] {
        t63_refused_for_its_value(src);
        let e = compile(src).expect_err(src);
        assert!(e.iter().any(|e| e.msg.contains(says)), "{src}: refused, but not saying {says:?}: {:?}", e.iter().map(|e| &e.msg).collect::<Vec<_>>());
    }
    // The parenthesis bound, both ways.
    let nest = |n: usize| format!("#a {{ width: calc({}1px{}); }}", "(".repeat(n), ")".repeat(n));
    assert!(compile(&nest(16)).is_ok(), "16 parentheses deep");
    let e = compile(&nest(17)).expect_err("17 deep");
    assert!(e.iter().any(|e| e.msg.contains("at most 16 deep")), "{:?}", e.iter().map(|e| &e.msg).collect::<Vec<_>>());
}

/// T64.4: `@fills` names a table of gradients, and `background-fill`
/// takes an entry's name. A name the table lacks is refused at build
/// time, naming the table.
#[test]
fn t64_4_a_fill_table_is_named_in_the_sheet() {
    let s = compile(
        "@fills { hero: linear-gradient(90deg, $accent, #ffffff); calm: linear-gradient(0deg, #000000, #ffffff); }\n\
         #a { background-fill: calm; }",
    )
    .unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    println!("background-fill: calm -> {:?}", s.base[0].setters);
    // The core's index is the entry's position plus one (`0` is no fill).
    assert_eq!(s.base[0].setters, [set("background_fill", Val::U8(2))], "`calm` is the table's second entry");
    let e = compile("@fills { hero: linear-gradient(90deg, #000000, #ffffff); }\n#a { background-fill: nope; }").expect_err("nope");
    assert!(e.iter().any(|e| e.msg.contains("`nope`") && e.msg.contains("hero")), "{:?}", e.iter().map(|e| &e.msg).collect::<Vec<_>>());
    t64_refused_for_its_reason("@fills { hero: linear-gradient(90deg, #000000, #ffffff); }\n#a { background-fill: nope; }", &["unknown at-rule `@fills`"]);
}

/// T64.4, the entries field by field: the angle's mapping onto the
/// core's (CSS's `90deg` runs left to right, the core's `0`), `turn`, `to
/// <side>` and the default, CSS's stop positions filled in, a role stop
/// kept as its role, a token stop, a colour function, the radial forms,
/// a name used above its table, and each refusal by its reason.
#[test]
fn t64_4_every_fill_form_lowers_field_by_field() {
    use crate::lower::{FillEntry, Shape};
    let s = lowered(
        "#a { background-fill: d; }\n\
         @tokens { ink: #102030; }\n\
         @fills {\n\
           a: linear-gradient(90deg, #000000, #ffffff);\n\
           b: linear-gradient(0.5turn, $accent, $ink 25%, rgb(255 0 0), #00ff00);\n\
           c: linear-gradient(#000000, #ffffff);\n\
           d: linear-gradient(to left, #000000 10%, #ffffff 90%);\n\
           e: radial-gradient(#000000, #ffffff);\n\
           f: radial-gradient(circle at 25% 75%, #000000, #ffffff);\n\
         }",
    );
    let pi = core::f64::consts::PI;
    let angles: Vec<String> = s.fills.iter().map(|f| format!("{}: {:?}", f.name, f.shape)).collect();
    println!("{angles:?}");
    let k = [0u8, 0, 0, 255];
    let w = [255u8, 255, 255, 255];
    let entry = |name: &str, at, color, roles, len, shape| FillEntry { name: name.into(), at, color, roles, len, shape, span: s.fills[0].span };
    let want = [
        entry("a", [0, 255, 0, 0], [k, w, k, k], [None; 4], 2, Shape::Linear { angle: 0.0 }),
        entry(
            "b",
            [0, 64, 159, 255], // 0%, 25%, then 62.5% halfway to 100%
            [[0, 0, 0, 0], [0x10, 0x20, 0x30, 255], [255, 0, 0, 255], [0, 255, 0, 255]],
            [Some(Role::Accent), None, None, None],
            4,
            Shape::Linear { angle: (pi / 2.0) as f32 },
        ),
        entry("c", [0, 255, 0, 0], [k, w, k, k], [None; 4], 2, Shape::Linear { angle: (pi / 2.0) as f32 }),
        entry("d", [26, 230, 0, 0], [k, w, k, k], [None; 4], 2, Shape::Linear { angle: (pi * 180.0 / 180.0) as f32 }),
        entry("e", [0, 255, 0, 0], [k, w, k, k], [None; 4], 2, Shape::Radial { center: [0.5, 0.5], radius: 1.0 }),
        entry("f", [0, 255, 0, 0], [k, w, k, k], [None; 4], 2, Shape::Radial { center: [0.25, 0.75], radius: 1.0 }),
    ];
    assert_eq!(s.fills.len(), want.len());
    for (got, want) in s.fills.iter().zip(&want) {
        let got = FillEntry { span: s.fills[0].span, ..got.clone() };
        assert_eq!(&got, want, "entry `{}`", want.name);
    }
    assert_eq!(s.base[0].setters, [set("background_fill", Val::U8(4))], "a name used above its table");
    // A number still selects an entry, as before T64.4.
    assert_eq!(lowered("#a { background-fill: 3; }").base[0].setters, [set("background_fill", Val::U8(3))]);
    for (src, says) in [
        ("#a { background-fill: hero; }", "the file has no `@fills` table"),
        ("@fills { a: linear-gradient(90deg, #000000, #ffffff); }\n#a { background-fill: b; }", "the file's `@fills` has `a`"),
        ("@fills { a: conic-gradient(#000000, #ffffff); }", "takes `linear-gradient(..)` or `radial-gradient(..)`"),
        ("@fills { a: linear-gradient(90deg, #000000); }", "has 1 stops: a fill takes 2 to 4"),
        ("@fills { a: linear-gradient(#000000, #111111, #222222, #333333, #444444); }", "has 5 stops"),
        ("@fills { a: linear-gradient(to top right, #000000, #ffffff); }", "a corner's angle depends on the box's size"),
        ("@fills { a: linear-gradient(90px, #000000, #ffffff); }", "a stop is a colour, a palette role or a token"),
        ("@fills { a: linear-gradient(#000000 60%, #ffffff 40%); }", "positions go backwards"),
        ("@fills { a: linear-gradient(#000000 120%, #ffffff); }", "from 0% to 100%"),
        ("@fills { a: radial-gradient(ellipse, #000000, #ffffff); }", "`ellipse`"),
        ("@fills { a: radial-gradient(at center, #000000, #ffffff); }", "a centre is `at <x>% <y>%`"),
        ("@fills { a: #000000; }", "takes `linear-gradient(..)`"),
        ("@fills { a: linear-gradient(#000000, #ffffff); }\n@fills { b: linear-gradient(#000000, #ffffff); }", "`@fills` is defined twice"),
        ("@fills { a: linear-gradient(#000000, #ffffff); a: linear-gradient(#000000, #ffffff); }", "fill `a` is defined twice"),
        ("@sheet s { @fills { a: linear-gradient(#000000, #ffffff); } }", "`@fills` belongs at the top level"),
    ] {
        let e = compile(src).expect_err(src);
        assert!(e.iter().any(|e| e.msg.contains(says)), "{src}: refused, but not saying {says:?}: {:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>());
    }
    // 255 entries fit, 256 do not.
    let table = |n: usize| format!("@fills {{ {} }}", (0..n).map(|i| format!("f{i}: linear-gradient(#000000, #ffffff);")).collect::<String>());
    assert_eq!(lowered(&table(255)).fills.len(), 255);
    let e = compile(&table(256)).expect_err("256 entries");
    assert!(e.iter().any(|e| e.msg.contains("more than 255 entries")), "{:?}", e.iter().map(|e| &e.msg).collect::<Vec<_>>());
    // The print round trip keeps the table.
    let (sheet, errs) = parse("@fills { a: linear-gradient(90deg, $accent, #ffffff 40%); }");
    assert!(errs.is_empty());
    let printed = sheet.to_string();
    assert_eq!(ok(&printed).to_string(), printed);
}

/// T64.5 (Q9, answered yes): an `!important` declaration beats a later,
/// more specific rule. [`crate::Sheet::select`] puts the rules in the
/// order the cascade applies them, so the important one comes last.
#[test]
fn t64_5_an_important_declaration_beats_a_more_specific_rule() {
    let s = lowered(".a { color: #111111 !important; width: 4px; }\n#a.a { color: #222222; }");
    let r: Vec<(String, Vec<Setter>)> =
        s.select(None).expect("top level").iter().map(|r| (shown(&r.selector), r.setters.clone())).collect();
    println!("in order: {r:?}");
    let last_colour = r.iter().rev().find_map(|(_, s)| s.iter().find(|x| x.method == "color")).expect("a colour");
    assert_eq!(last_colour.value, Val::Color([0x11, 0x11, 0x11, 0xff]), "the specific rule's colour still wins");
    // The unimportant declaration keeps its own rule's place.
    assert!(r.iter().any(|(sel, s)| sel == ".a" && s.iter().any(|x| x.method == "width")), "`width` lost its rule");
    t64_refused_for_its_reason("#t { color: #ffffff !importnt; }", &["`!important` is not in v1"]);
}

/// T64.6: `:readonly` and `:disabled` are states (Q7's two-phase
/// `:disabled`). A `:disabled` rule may not set `disabled` — the cascade
/// would match on its own output — and says so.
#[test]
fn t64_6_readonly_and_disabled_are_states() {
    let r = t64_rules("TextInput:readonly { color: #111111; }\n.go:disabled { background: #222222; }");
    println!("{r:?}");
    assert_eq!(r.len(), 2, "both state rules lower");
    let s = compile("TextInput:readonly { color: #111111; }\n.go:disabled { background: #222222; }").expect("compiles");
    assert!(s.base.iter().all(|r| r.selector.has_state()), "a lowered rule lost its state");
    t64_refused_for_its_reason(".go:disabled { disabled: false; }", &["`:disabled` is not in v1"]);
    t64_refused_for_its_reason(".go:disabled:readonly { disabled: true; }", &["`:disabled` is not in v1", "`:readonly` is not in v1"]);
}

/// T64.6, each form: both states lower to their `StateSet` constants and
/// count as a class; `:disabled` in a step is refused (the cascade
/// resolves only the node it cascades), so is a `:disabled` rule setting
/// `disabled` however it is spelt — in a list, nested, through `!important`
/// — while the same declaration in a rule without the state, and the state
/// with any other declaration, are accepted.
#[test]
fn t64_6_every_state_form_and_refusal() {
    use crate::lower::{specificity, state_const};
    assert_eq!(state_const("readonly"), Some("READONLY"));
    assert_eq!(state_const("disabled"), Some("DISABLED"));
    let s = lowered(".go:disabled { color: #000000; }\nTextInput:readonly:focused { color: #ffffff; }\n#card:readonly .go:disabled { width: 4px; }");
    let keys: Vec<(String, u16)> = s.base.iter().map(|r| (shown(&r.selector), specificity(&r.selector))).collect();
    println!("{keys:?}");
    assert_eq!(keys, [(".go:disabled".to_string(), 64), ("TextInput:readonly:focused".to_string(), 65), ("#card:readonly .go:disabled".to_string(), 1024 + 96)]);
    // The declaration is fine without the state, and the state without it.
    lowered(".go { disabled: true; }\n.go:disabled { cursor: not-allowed; }\n.go:readonly { disabled: true; }");
    for (src, says) in [
        ("#card:disabled .go { width: 4px; }", "`:disabled` stands in a selector's subject only"),
        ("#card:disabled > .go:hovered { width: 4px; }", "`:disabled` stands in a selector's subject only"),
        (".go:disabled { disabled: false; }", "a `:disabled` rule may not"),
        (".a, .go:disabled { color: #000000; disabled: true; }", "a `:disabled` rule may not"),
        ("#card { &:disabled { disabled: true; } }", "a `:disabled` rule may not"),
        (".go:disabled { disabled: true !important; }", "a `:disabled` rule may not"),
    ] {
        let e = compile(src).expect_err(src);
        let shown: Vec<String> = e.iter().map(|e| e.at("t.lss")).collect();
        println!("{src}: {shown:?}");
        assert!(e.iter().any(|e| e.msg.contains(says)), "{src}: refused, but not saying {says:?}: {shown:?}");
    }
}

/// T64.7: `@media` with the window's width, height and scale and the
/// theme. A media block is a sheet the host includes or not, so its rules
/// are not top-level rules. No platform or pointer query: that is `cfg`'s.
#[test]
fn t64_7_a_media_block_lowers_beside_the_top_level_rules() {
    let s = compile(
        "#t { font-size: 14px; }\n\
         @media (min-width: 600px) and (prefers-color-scheme: dark) { #t { font-size: 20px; } }\n\
         @media (max-height: 400px), (min-resolution: 2dppx) { #t { padding: 2px; } }",
    )
    .unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()));
    println!("top level {:?}", s.base.iter().map(|r| shown(&r.selector)).collect::<Vec<_>>());
    assert_eq!(s.base.len(), 1, "a media block's rules leaked into the top level");
    for src in ["@media (pointer: coarse) { #t { width: 1px; } }", "@media (platform: android) { #t { width: 1px; } }"] {
        t64_refused_for_its_reason(src, &["`@media` is not in v1"]);
    }
}

/// T64.7, each form: conditions merge into inclusive bounds (`width` is
/// both), `x` is `dppx`, a scheme is a word; a comma list is several
/// queries; a block inside `@sheet` is that sheet's, after the top-level
/// ones; and every refusal, with the three bounds a hostile file meets
/// first, is at the `line:col` it names.
#[test]
fn t64_7_every_media_form_and_refusal() {
    use crate::lower::{Query, Scheme};
    let s = lowered(
        "@media (min-width: 600px) and (max-width: 900px) and (min-width: 700px) { #t { width: 1px; } }\n\
         @media (width: 500px), (min-resolution: 2x) and (prefers-color-scheme: light) { #t { width: 2px; } }\n\
         @sheet calm { #t { color: #000000; } @media (max-height: 300px) { #t { padding: 1px; } } }",
    );
    let q = |m: usize| s.media[m].any.clone();
    assert_eq!(q(0), [Query { min_width: 700.0, max_width: 900.0, ..Query::ALL }], "`and` merges to the tighter bound");
    assert_eq!(
        q(1),
        [Query { min_width: 500.0, max_width: 500.0, ..Query::ALL }, Query { min_scale: 2.0, scheme: Scheme::Light, ..Query::ALL }]
    );
    assert!(s.base.is_empty() && s.blocks[0].rules.len() == 1, "a media rule leaked into a sheet's own rules");
    let top: Vec<usize> = s.select_media(None).unwrap().iter().map(|m| m.rules.len()).collect();
    let calm: Vec<f32> = s.select_media(Some("calm")).unwrap().iter().map(|m| m.any[0].max_height).collect();
    println!("top {top:?}, calm's max-heights {calm:?}");
    assert_eq!(top.len(), 2, "the top level's blocks");
    assert_eq!(calm, [f32::INFINITY, f32::INFINITY, 300.0], "`@sheet calm` selects the top level's blocks, then its own");
    assert!(s.select_media(Some("loud")).is_err(), "a sheet the file lacks");
    assert_eq!(s.all_rules().count(), 4, "the tree checks see every media rule");
    for (src, says, line, col) in [
        ("@media (min-width: 4em) { }", "`min-width` takes a non-negative length in `px`, not `4em`", 1, 20),
        ("@media (max-width: -4px) { }", "takes a non-negative length", 1, 20),
        ("@media (resolution: 0dppx) { }", "a positive resolution", 1, 21),
        ("@media (min-height: wide) { }", "takes a number, not `wide`", 1, 21),
        ("@media (prefers-color-scheme: blue) { }", "`light` or `dark`, not `blue`", 1, 31),
        ("@media (prefers-color-scheme: dark) and (prefers-color-scheme: light) { }", "can never match", 1, 41),
        ("@media (min-width: 900px) and (max-width: 600px) { }", "least `width` (900) is above its greatest (600)", 1, 8),
        ("@media (max-widht: 4px) { }", "did you mean `max-width`?", 1, 8),
        ("@media (orientation: portrait) { }", "unknown media feature `orientation`", 1, 8),
        ("@media (any-pointer: fine) { }", "`cfg` is the tool", 1, 8),
        ("@media (hover: hover) { }", "`cfg` is the tool", 1, 8),
        ("#t { @media (min-width: 4px) { } }", "at-rules belong at the top level", 1, 6),
        ("@media (min-width: 4px) { @sheet a { } }", "a media block holds rules only", 1, 27),
        ("@media (min-width: 4px) { #t { no-such: 1px; } }", "unknown property", 1, 32),
    ] {
        let e = compile(src).expect_err(src);
        let shown: Vec<String> = e.iter().map(|e| e.at("t.lss")).collect();
        println!("{src}: {shown:?}");
        assert!(
            e.iter().any(|e| e.msg.contains(says) && (e.span.line, e.span.col) == (line, col)),
            "{src}: not refused with {says:?} at {line}:{col}: {shown:?}"
        );
    }
    // The bounds, each refused at the first block, query or condition past
    // it, and the count just under each accepted.
    let blocks = |n: usize| (0..n).map(|_| "@media (min-width: 1px) { }\n").collect::<String>();
    lowered(&blocks(crate::parser::MAX_MEDIA));
    let e = compile(&blocks(crate::parser::MAX_MEDIA + 1)).expect_err("one block too many");
    assert!(e.iter().any(|e| e.msg.contains("at most 64 `@media`") && e.span.line == 65), "{e:?}");
    let queries = |n: usize| format!("@media {} {{ }}", vec!["(min-width: 1px)"; n].join(", "));
    lowered(&queries(crate::parser::MAX_MEDIA_QUERIES));
    let e = compile(&queries(crate::parser::MAX_MEDIA_QUERIES + 1)).expect_err("one query too many");
    assert!(e.iter().any(|e| e.msg.contains("lists at most 16 queries")), "{e:?}");
    let conds = |n: usize| format!("@media {} {{ }}", vec!["(min-width: 1px)"; n].join(" and "));
    lowered(&conds(crate::parser::MAX_MEDIA_CONDS));
    let e = compile(&conds(crate::parser::MAX_MEDIA_CONDS + 1)).expect_err("one condition too many");
    assert!(e.iter().any(|e| e.msg.contains("joins at most 8 conditions")), "{e:?}");
}

/// The `t64_*` refusal check, both ways, so it is not vacuous while the
/// gates are ignored: a refusal for another reason passes; today's
/// refusal, and a missing property, each fail it.
#[test]
fn t64_the_refusal_check_tells_its_reason_from_todays() {
    t64_refused_for_its_reason("#a { padding: -4px; }", &["`@media` is not in v1"]);
    for (src, today) in [
        // `@media` was today's refusal until T64.7 built it.
        ("@keyframes k { }", "`@keyframes` is not in v1"),
        ("#a { no-such-property: 1px; }", "`@media` is not in v1"),
    ] {
        let caught = std::panic::catch_unwind(|| t64_refused_for_its_reason(src, &[today]));
        assert!(caught.is_err(), "{src}: refused with {today:?} and passed as its own reason");
    }
}

/// **M95/T95.6 (R-i-style-2): a function's arguments nest to a bound, as
/// `calc()`'s parentheses do.** `atom` parsed a function's arguments by
/// calling `value()` again with no depth count, so about 5,000 nested
/// `f(` ran the parser out of stack: an abort, which no panic screen and
/// no `include_lss!` error can report. Compiled on a thread with a 2 MiB
/// stack, a thread's default, so the depth is what decides and not this
/// test's own stack. The control is the same nesting inside `calc(`,
/// whose bound already held. The other direction: nesting at the bound
/// compiles.
#[test]
fn function_arguments_nest_to_a_bound() {
    let run = |src: String| {
        std::thread::Builder::new()
            .stack_size(2 << 20)
            .spawn(move || compile(&src).map(|_| ()).map_err(|e| e.iter().map(|e| e.at("t.lss")).collect::<Vec<_>>()))
            .expect("the thread starts")
            .join()
            .expect("the compile did not panic")
    };
    let nested = |open: &str, n: usize| format!("#a {{ color: {}red{}; }}", open.repeat(n), ")".repeat(n));
    for n in [5_000usize, 20_000] {
        let r = run(nested("f(", n));
        println!("f( nested {n} deep: {r:?}");
        let e = r.expect_err("a function nested past the bound compiled");
        assert!(
            e.iter().any(|m| m.contains("nest") && m.contains(&crate::parser::MAX_FN_DEPTH.to_string())),
            "{n} deep: no error names the nesting bound: {e:?}"
        );
        let c = run(nested("calc(", n));
        println!("calc( nested {n} deep: {}", if c.is_err() { "refused" } else { "compiled" });
        assert!(c.is_err(), "the control: calc nested {n} deep compiled");
    }
    // At the bound: `f(` nested `MAX_FN_DEPTH` deep is refused only for
    // what it is (an unknown colour function), not for its depth.
    let at = run(nested("f(", crate::parser::MAX_FN_DEPTH)).expect_err("`f()` is no colour");
    println!("f( nested {} deep: {at:?}", crate::parser::MAX_FN_DEPTH);
    assert!(!at.iter().any(|m| m.contains("nest")), "nesting at the bound was refused for its depth: {at:?}");
}


/// **Every name-bearing part of the grammar refuses an empty name** —
/// M97/T97.24's sibling sweep after R-k-core-style-lss-2. The kinds are
/// enumerated by exhaustive matches over [`Part`] and [`Item`], so a part
/// or an at-rule added later does not compile until it says what its
/// empty name is (or that it has none). Not a differential of the two
/// lowerings: both call `compile`, so one would agree on every case.
#[test]
fn every_name_bearing_part_refuses_an_empty_name() {
    // A selector part's empty spelling, or `None` for a part with no name.
    fn part(p: &Part) -> Option<&'static str> {
        match p {
            Part::Id(_) => Some("# { color: #ff0000; }"),
            Part::Class(_) => Some(". { color: #ff0000; }"),
            Part::State(_) => Some("#t: { color: #ff0000; }"),
            // A kind is an identifier, which the lexer never reads empty.
            Part::Kind(_) => None,
            Part::Any => None,
        }
    }
    // An item's empty name.
    fn item(i: &Item) -> Option<&'static str> {
        match i {
            // A rule's names are its parts'.
            Item::Rule(_) => None,
            Item::Tokens(_) => Some("@tokens { : 1px; }"),
            Item::Sheet(_) => Some("@sheet { #t { color: #ff0000; } }"),
            Item::Theme(_) => Some("@theme { accent: #000000; }"),
            Item::Fills(_) => Some("@fills { : linear-gradient(#000000, #ffffff); }"),
            Item::Media(_) => Some("@media () { #t { color: #ff0000; } }"),
        }
    }
    let parts = [Part::Id("t".into()), Part::Class("c".into()), Part::State("hovered".into()), Part::Kind("label".into()), Part::Any];
    let sheet = ok("@tokens { gap: 1px; }\n@sheet s { #t { color: #ff0000; } }\n@theme dark { accent: #000000; }\n\
                    @fills { g: linear-gradient(#000000, #ffffff); }\n@media (min-width: 4px) { #t { color: #ff0000; } }\n#t { color: #ff0000; }");
    let mut cases: Vec<(String, &str)> = Vec::new();
    cases.extend(parts.iter().filter_map(|p| part(p).map(|c| (format!("part {p:?}"), c))));
    cases.extend(sheet.items.iter().filter_map(|i| item(i).map(|c| (format!("item {}", item_name(i)), c))));
    // A token reference and an at-rule are spelled by sigil alone.
    cases.push(("token reference".into(), "@tokens { gap: 1px; }\n#t { padding: $; }"));
    cases.push(("at-rule".into(), "@ { }"));
    let mut wrong = Vec::new();
    for (what, src) in &cases {
        match crate::compile(src) {
            Ok(s) => wrong.push(format!("{what}: `{src}` compiled, to {s:?}")),
            Err(e) => println!("{what:>26}: {}", e[0].at("t.lss")),
        }
    }
    println!("{} empty-name cases, {} compiled (bound 0)", cases.len(), wrong.len());
    assert!(cases.len() >= 9, "setup: the enumeration found {} cases", cases.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn item_name(i: &Item) -> &'static str {
    match i {
        Item::Rule(_) => "rule",
        Item::Tokens(_) => "@tokens",
        Item::Sheet(_) => "@sheet",
        Item::Theme(_) => "@theme",
        Item::Fills(_) => "@fills",
        Item::Media(_) => "@media",
    }
}

/// **Every numeric property refuses a number the core would not keep** —
/// M97/T97.24's sibling sweep after R-k-core-style-lss-6 (decision Q13:
/// refuse, not clamp). Each row of [`crate::lower::PROPERTIES`] is judged
/// through an exhaustive match on its `Takes`, so a property added later
/// with a numeric kind is judged here, and a new kind does not compile
/// until it says what is out of its range.
#[test]
fn every_numeric_property_refuses_an_out_of_range_number() {
    use crate::lower::{Takes, PROPERTIES};
    // Out-of-range values for a kind, or `None` for a kind with no number.
    fn out_of_range(t: Takes) -> Option<&'static [&'static str]> {
        Some(match t {
            Takes::Length => &["-10px", "fixed(-10px)", "1e39px"],
            Takes::Edges | Takes::Edge => &["-1px", "1e39px"],
            // Any finite px is a radius: at or below 0 draws square
            // corners, which is what it says. Only a non-finite one is out.
            Takes::Px => &["1e39px"],
            Takes::MarginEdges | Takes::MarginEdge => &["-1px", "256px"],
            Takes::Number => unreachable!("no property takes a bare number with no range since M97/T97.24"),
            Takes::Dim => &["-0.1", "1.1", "7"],
            Takes::Weight => &["0", "-400", "1001"],
            Takes::LineHeight => &["0", "-2", "16", "0.01"],
            Takes::Opacity => &["-0.1", "1.1", "101%"],
            Takes::Byte => &["-1px", "256px"],
            Takes::Index => &["-1", "256"],
            Takes::LineGap => &["-1px", "255px"],
            Takes::Limit => &["0px", "-1px", "65536px"],
            Takes::Ratio => &["0", "-1", "0 / 1"],
            Takes::Millis => &["-10ms", "2560ms"],
            Takes::BoxShadow => &["1px 1px -1px", "128px 0px 1px", "1e39px"],
            Takes::Colour
            | Takes::Align
            | Takes::Cursor
            | Takes::Overflow
            | Takes::TextAlign
            | Takes::Justify
            | Takes::BoxOverflow
            | Takes::TextDecoration
            | Takes::Bool => return None,
        })
    }
    let mut wrong = Vec::new();
    let (mut rows, mut cases) = (0, 0);
    for p in PROPERTIES {
        let Some(values) = out_of_range(p.takes) else { continue };
        rows += 1;
        for v in values {
            cases += 1;
            let src = format!("#t {{ {}: {v}; }}", p.name);
            if let Ok(s) = crate::compile(&src) {
                wrong.push(format!("`{src}` compiled, to {:?}", s));
            }
        }
    }
    println!("{rows} numeric properties of {}, {cases} out-of-range values, {} compiled (bound 0)", PROPERTIES.len(), wrong.len());
    assert!(rows >= 25, "setup: only {rows} numeric rows: the enumeration is blind");
    assert!(wrong.is_empty(), "{} of {cases} compiled:\n{}", wrong.len(), wrong.join("\n"));
}
