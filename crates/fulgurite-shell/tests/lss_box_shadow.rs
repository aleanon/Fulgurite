//! **A `box-shadow` declaration replaces the whole shadow** — M100/T100.32
//! (R-o-core-style-lss-1, Q5 (a), `docs/plan-review-fixes-fc924cb5.md`).
//!
//! CSS's `box-shadow` is one property: a later declaration replaces the
//! earlier one whole. The lowering wrote only the setters a form spelled,
//! so `.x { box-shadow: 0px 8px 16px #ff000080 }` then `#card .x {
//! box-shadow: 24px }` kept the earlier offset (0, 8) and the red colour
//! under the later blur. Every form now writes all three setters (`shadow`,
//! `shadow_offset`, `shadow_color`), with the drop and the default colour
//! for what it omits.
//!
//! Through the run-time reader (`lss::load_str`); the compile-time lowering
//! is the same function (`fulgurite_lss::lower`), and `lss_parity.rs` holds
//! the two to one another.

use fulgurite::display::{Color, SHADOW_COLOR};
use fulgurite::{App as DeriveApp, StaticTree, Widget};
use fulgurite_shell::{lss, Host};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner {
    #[widget_class("x")]
    x: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("card")]
    card: Inner,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const RED: Color = Color(255, 0, 0, 128);

/// A node's shadow: blur, offset (`None` is the drop), colour.
type Shadow = (f32, Option<(f32, f32)>, Color);

/// The `.x` node's shadow under `sheet`.
fn shadow(sheet: &str) -> Shadow {
    let rules = lss::load_str("shadow.lss", sheet, None).unwrap_or_else(|e| panic!("{sheet}: {e:?}"));
    let mut h: Host<App> = Host::new(App::default(), 200, 100);
    h.set_stylesheet(Box::leak(rules.into_boxed_slice()));
    h.pump();
    let i = <Ui as Widget>::SUB_TABLE.iter().position(|d| d.classes.contains(&"x")).expect("the .x node");
    let s = &h.styles[i];
    (s.shadow, s.shadow_offset.point().map(|p| (p.x, p.y)), s.shadow_color)
}

/// The default colour a colourless form writes is the core's.
#[test]
fn the_lowerings_default_colour_is_the_cores() {
    let [r, g, b, a] = fulgurite_lss::lower::SHADOW_COLOR;
    assert_eq!(Color(r, g, b, a), SHADOW_COLOR);
}

#[test]
fn a_later_short_form_replaces_the_offset_and_the_colour() {
    let cases: [(&str, &str, Shadow); 4] = [
        (
            "the one-length form over the full form",
            ".x { box-shadow: 0px 8px 16px #ff000080; }\n#card .x { box-shadow: 24px; }",
            (24.0, None, SHADOW_COLOR),
        ),
        (
            "the colourless full form over a red one",
            ".x { box-shadow: 0px 8px 16px #ff000080; }\n#card .x { box-shadow: 2px 3px 4px; }",
            (4.0, Some((2.0, 3.0)), SHADOW_COLOR),
        ),
        (
            "`none` over the full form",
            ".x { box-shadow: 0px 8px 16px #ff000080; }\n#card .x { box-shadow: none; }",
            (0.0, None, SHADOW_COLOR),
        ),
        // The accepting direction: a full form alone sets all three.
        ("the full form alone", ".x { box-shadow: 0px 8px 16px #ff000080; }", (16.0, Some((0.0, 8.0)), RED)),
    ];
    let mut bad = Vec::new();
    for (what, sheet, want) in cases {
        let got = shadow(sheet);
        println!("{what}: blur {}, offset {:?} (None is the drop), colour {:?} (want {want:?})", got.0, got.1, got.2);
        if got != want {
            bad.push(format!("{what}: {got:?}, want {want:?}"));
        }
    }
    assert!(bad.is_empty(), "a later `box-shadow` kept part of an earlier one:\n  {}", bad.join("\n  "));
}

/// Accepted values for each property that lowers to more than one setter.
fn samples(property: &str) -> Option<&'static [&'static str]> {
    Some(match property {
        "box-shadow" => &["12px", "none", "0px 8px 16px #ff000080", "2px 3px 4px", "-2px 4px 8px rgb(0 0 0 / 30%)"],
        _ => return None,
    })
}

/// **The family, by the program** (rule 22): every property the lowering
/// says may write more than one setter (`fulgurite_lss::lower::ALSO`) is
/// replaced whole: for every ordered pair of its accepted forms, the node
/// styled by the earlier and then the later declaration is styled exactly
/// as by the later alone. Printed; floor `box-shadow`. A property in
/// `ALSO` with no samples here fails by name.
#[test]
fn every_multi_setter_property_is_replaced_whole() {
    let mut props: Vec<&str> = fulgurite_lss::lower::ALSO.iter().map(|a| a.property).collect();
    props.dedup();
    println!("multi-setter properties: {props:?} (floor [\"box-shadow\"])");
    assert!(props.contains(&"box-shadow"), "setup: box-shadow is not among ALSO's properties");
    let style = |sheet: &str| {
        let rules = lss::load_str("whole.lss", sheet, None).unwrap_or_else(|e| panic!("{sheet}: {e:?}"));
        let mut h: Host<App> = Host::new(App::default(), 200, 100);
        h.set_stylesheet(Box::leak(rules.into_boxed_slice()));
        h.pump();
        let i = <Ui as Widget>::SUB_TABLE.iter().position(|d| d.classes.contains(&"x")).expect("the .x node");
        h.styles[i]
    };
    let mut bad = Vec::new();
    let mut pairs = 0;
    for p in props {
        let values = samples(p).unwrap_or_else(|| panic!("`{p}` lowers to more than one setter and has no samples here"));
        for a in values {
            for b in values {
                pairs += 1;
                let both = style(&format!(".x {{ {p}: {a}; }}\n#card .x {{ {p}: {b}; }}"));
                let later = style(&format!("#card .x {{ {p}: {b}; }}"));
                if both != later {
                    bad.push(format!("`{p}: {a}` then `{p}: {b}`"));
                }
            }
        }
    }
    println!("{pairs} ordered pairs, {} kept part of the earlier declaration (bound 0): {bad:?}", bad.len());
    assert!(bad.is_empty(), "a later declaration kept part of an earlier one: {bad:?}");
}
