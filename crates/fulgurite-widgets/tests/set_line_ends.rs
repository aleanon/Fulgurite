//! **A value an application sets holds the line breaks its field keeps** —
//! M98/R-m-close-4 (`docs/results-review-f0cbf519.md` §7), found building
//! T98.6's index half.
//!
//! T98.6 made typing, paste and composition keep only what a field can
//! lay out (`edit::printable`): a single-line field keeps no line break,
//! and a multi-line one keeps each as `'\n'`, the one break `TextArea`'s
//! line helpers read. `set_str`, `new` and `insert`, the application's
//! paths, wrote the text as given:
//!
//! - a `TextInput` set to `"a\nb"` held a break every measurer lays out
//!   on a second line;
//! - a `TextArea` set to `"ab\u{2028}cd"` was one line to Home and End and
//!   two to the measurer, so Home on `cd` went to the start of `ab`.

use fulgurite::text::ends_line;
use fulgurite::{BlockMetrics, TextMeasure};
use fulgurite_widgets::{TextArea, TextInput};

/// Lines the core's stand-in measurer lays `s` out on.
fn lines(s: &str) -> u32 {
    let h = BlockMetrics.measure(s, 16.0, f32::INFINITY).h;
    (h / 16.0).round() as u32
}

#[test]
fn a_single_line_field_set_by_the_application_keeps_no_line_break() {
    for (how, set) in [
        ("new", Box::new(|s: &str| TextInput::<String>::new(s)) as Box<dyn Fn(&str) -> TextInput<String>>),
        (
            "set_str",
            Box::new(|s: &str| {
                let mut f = TextInput::<String>::new("");
                f.set_str(s);
                f
            }),
        ),
        (
            "insert",
            Box::new(|s: &str| {
                let mut f = TextInput::<String>::new("");
                f.insert(s);
                f
            }),
        ),
    ] {
        for given in ["a\nb", "a\r\nb", "a\rb", "a\u{2028}b", "a\u{2029}b", "a\u{85}b"] {
            let f = set(given);
            let v = f.as_str();
            println!("TextInput::{how}({given:?}) holds {v:?}, {} line(s)", lines(v));
            assert!(!v.chars().any(ends_line), "TextInput::{how}({given:?}) holds a line break: {v:?}");
            assert_eq!(lines(v), 1, "TextInput::{how}({given:?}) lays out on {} lines", lines(v));
            assert_eq!(v, "ab", "TextInput::{how}({given:?}) kept {v:?}, not the printable characters");
        }
    }
}

#[test]
fn a_text_areas_home_and_end_agree_with_its_measurer_on_a_set_value() {
    for given in ["ab\u{2028}cd", "ab\u{2029}cd", "ab\rcd", "ab\r\ncd", "ab\u{85}cd", "ab\u{b}cd", "ab\u{c}cd"] {
        for how in ["new", "set_str", "insert"] {
            let mut a = match how {
                "new" => TextArea::<String>::new(given),
                "set_str" => {
                    let mut a = TextArea::<String>::new("");
                    a.set_str(given);
                    a
                }
                _ => {
                    let mut a = TextArea::<String>::new("");
                    a.insert(given);
                    a
                }
            };
            let v = a.as_str().to_string();
            assert_eq!(lines(&v), 2, "setup: TextArea::{how}({given:?}) holds {v:?}, which the measurer does not lay on two lines");
            assert_eq!(a.caret(), v.len(), "setup: the caret is not at the end");
            a.move_home();
            let home = a.caret();
            a.move_end();
            let end = a.caret();
            println!("TextArea::{how}({given:?}) holds {v:?}: Home at {home}, End at {end}, of {}", v.len());
            assert_eq!(&v[home..], "cd", "TextArea::{how}({given:?}): Home went to byte {home} of {v:?}, not the start of the measurer's second line");
            assert_eq!(end, v.len(), "TextArea::{how}({given:?}): End went to {end}");
            assert_eq!(v, "ab\ncd", "TextArea::{how}({given:?}) kept {v:?}: a line break other than `\\n`");
        }
    }
}
