//! **An insert leaves the caret on a grapheme boundary** — M100/T100.6
//! (`docs/plan-review-fixes-fc924cb5.md`, R-o-widgets-text-4).
//!
//! Text that joins the cluster after it (an `e` typed before a lone
//! U+0301, 🇳 before 🇴) ends inside that cluster. `insert` advanced the
//! caret by the inserted bytes, so it was left inside a grapheme and the
//! next keystroke split the cluster ("🇳x🇴", "ex\u{301}"). The caret now
//! steps to the first boundary at or after the inserted text; **a
//! composition's range stays exactly the composed bytes**, because the
//! next composition removes that range, and one snapped with the caret
//! would delete the 🇴 the composed 🇳 merged with.
//!
//! Two parts: R9's `merge.rs` cases by name, and R9's fuzz harness
//! (`fz/src/main.rs`) committed as a seeded sweep: 40 seeds by 200 steps
//! under Complex shaping on the pinned face, over every kind here that
//! takes `Event::Text` (`TextInput`, `TextArea`, `NumberInput`,
//! `SearchField`, `RichTextEditor`; printed), asserting after every step a
//! caret on a boundary, a composition's range equal to the bytes composed,
//! and no panic. Seeds are fixed, so the run is the same everywhere.

#[path = "fonts/pinned.rs"]
mod pinned;

use fulgurite::event::{Composition, Key, Mods, PointerButton};
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree};
use fulgurite_shell::fonts::Shaping;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::{NumberInput, RichTextEditor, SearchField, Selectable, TextArea, TextInput};
use unicode_segmentation::GraphemeCursor;

fn gb(s: &str, at: usize) -> bool {
    if at > s.len() || !s.is_char_boundary(at) {
        return false;
    }
    GraphemeCursor::new(at, s.len(), true).is_boundary(s, 0).unwrap_or(false)
}

const FLAG_N: &str = "\u{1F1F3}";
const FLAG_O: &str = "\u{1F1F4}";

#[test]
fn an_insert_before_an_extender_steps_past_its_cluster() {
    // 🇳 typed before 🇴.
    let mut f: TextInput = TextInput::new(FLAG_O);
    f.move_home();
    f.insert(FLAG_N);
    println!("TextInput 🇴, Home, insert 🇳: caret {} of {}", f.caret(), f.as_str().len());
    assert!(gb(f.as_str(), f.caret()), "TextInput: caret {} is inside a grapheme of {:?}", f.caret(), f.as_str());
    f.insert("x");
    assert_eq!(f.as_str(), "\u{1F1F3}\u{1F1F4}x", "TextInput: typing after the flag split it");
    // `e` typed before a lone combining acute.
    let mut g: TextInput = TextInput::new("\u{301}");
    g.move_home();
    g.insert("e");
    println!("TextInput U+0301, Home, insert e: caret {}", g.caret());
    assert!(gb(g.as_str(), g.caret()), "TextInput: caret {} inside \"e\\u{{301}}\"", g.caret());
    g.insert("x");
    assert_eq!(g.as_str(), "e\u{301}x", "TextInput: the accent moved to the next letter");
    // A TextArea, on its second line.
    let mut a: TextArea = TextArea::new("a\n\u{301}b");
    a.move_line(1);
    a.move_home();
    a.insert("e");
    println!("TextArea \"a\\n\\u{{301}}b\", line 1, Home, insert e: caret {}", a.caret());
    assert!(gb(a.as_str(), a.caret()), "TextArea: caret {} inside a grapheme of {:?}", a.caret(), a.as_str());
}

#[test]
fn a_composition_keeps_its_bytes_and_its_caret_on_a_boundary() {
    for kind in ["TextInput", "TextArea"] {
        let (s, caret, pre, again, cancelled) = match kind {
            "TextInput" => {
                let mut c: TextInput = TextInput::new(FLAG_O);
                c.move_home();
                c.compose(Composition::Preedit(FLAG_N, None));
                let r = (c.as_str().to_owned(), c.caret(), c.preedit());
                c.compose(Composition::Preedit(FLAG_N, None));
                let again = c.as_str().to_owned();
                c.compose(Composition::Cancel);
                (r.0, r.1, r.2, again, c.as_str().to_owned())
            }
            _ => {
                let mut c: TextArea = TextArea::new(FLAG_O);
                c.move_home();
                c.compose(Composition::Preedit(FLAG_N, None));
                let r = (c.as_str().to_owned(), c.caret(), c.preedit());
                c.compose(Composition::Preedit(FLAG_N, None));
                let again = c.as_str().to_owned();
                c.compose(Composition::Cancel);
                (r.0, r.1, r.2, again, c.as_str().to_owned())
            }
        };
        println!("{kind}: Preedit(🇳) before 🇴: preedit {pre:?}, caret {caret}; again {again:?}; cancelled {cancelled:?}");
        assert!(gb(&s, caret), "{kind}: caret {caret} inside a grapheme of {s:?}");
        assert_eq!(again, format!("{FLAG_N}{FLAG_O}"), "{kind}: a second Preedit deleted 🇴");
        assert_eq!(pre, Some(0..FLAG_N.len()), "{kind}: the preedit is not exactly the composed bytes");
        assert_eq!(cancelled, FLAG_O, "{kind}: a Cancel did not leave 🇴 alone");
    }
}

fn pinned_stack() -> FontStack {
    FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses").with_shaping(Shaping::Complex)
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("ti")]
    ti: TextInput,
    #[widget_id("ta")]
    ta: TextArea,
    #[widget_id("ni")]
    ni: NumberInput,
    #[widget_id("sf")]
    sf: SearchField,
    #[widget_id("se")]
    se: Selectable<String>,
    #[widget_id("ed")]
    ed: RichTextEditor,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// R9's pieces: clusters that join what follows (accents, flag halves,
/// ZWJ, skin tones), bidi, ignorables, line breaks and control characters.
const PIECES: &[&str] = &[
    "a", "b", " ", "e\u{301}", "\u{301}", "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}", "\u{1F1F3}\u{1F1F4}",
    "\u{1F1F3}", "\u{1F1F4}", "ש", "שלום ", "عربي", "لا", "\u{2212}", "x", "é", "\t", "\n", "\r\n", "\r", "1",
    "क्\u{200D}ष", "र्\u{200D}य", "\u{AD}", "\u{200B}", "\u{2028}", "\u{2029}", "\u{FEFF}", "\u{202E}", "\u{2066}",
    "ไทย", "中文", "\u{1F44D}\u{1F3FB}", "\u{1F3FB}", "\u{2764}\u{FE0F}", "\u{FE0F}", "\u{200D}", "**", "`", "# ",
    "\u{85}", "\u{0B}", "\u{0C}", "123", "(", ")", "\u{1C}", "ff", "fi",
];

/// One field's caret, selection and composition, read for the check.
struct Field<'a> {
    name: &'static str,
    text: &'a str,
    caret: usize,
    preedit: Option<core::ops::Range<usize>>,
}

fn fields(ui: &Ui) -> [Field<'_>; 5] {
    let ni = ui.ni.field();
    [
        Field { name: "TextInput", text: ui.ti.as_str(), caret: ui.ti.caret(), preedit: ui.ti.preedit() },
        Field { name: "TextArea", text: ui.ta.as_str(), caret: ui.ta.caret(), preedit: ui.ta.preedit() },
        Field { name: "NumberInput", text: ni.as_str(), caret: ni.caret(), preedit: ni.preedit() },
        Field { name: "SearchField", text: ui.sf.field.as_str(), caret: ui.sf.field.caret(), preedit: ui.sf.field.preedit() },
        Field {
            name: "RichTextEditor",
            text: ui.ed.input.as_str(),
            caret: ui.ed.input.caret(),
            preedit: ui.ed.input.preedit(),
        },
    ]
}

#[test]
fn a_seeded_sweep_keeps_every_caret_on_a_boundary() {
    let stack = pinned_stack();
    let mut m = FontMetrics::new(stack.clone());
    let (seeds, steps) = (40u64, 200usize);
    let mut bad = vec![];
    let (mut inserts, mut composed, mut kinds_typed) = (0usize, 0usize, std::collections::BTreeSet::new());
    for seed in 1..=seeds {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut app = App::default();
        app.ui.se = Selectable::new(String::from("Hello שלום world عربي क्ष 中文 e\u{301} \u{1F468}\u{200D}\u{1F469}"));
        app.ui.ed = RichTextEditor::new("# Title\n**bold** text");
        let mut h: Host<App> = Host::new(app, 400, 600);
        h.set_stylesheet(&[
            Rule::new(Selector::Id("ti"), Patch::new().width(Length::Fixed(120.0))),
            Rule::new(Selector::Id("ta"), Patch::new().width(Length::Fixed(120.0)).height(Length::Fixed(100.0))),
            Rule::new(Selector::Id("se"), Patch::new().width(Length::Fixed(150.0))),
        ]);
        h.pump_with(&mut m);
        let mut log: Vec<String> = vec![];
        for step in 0..steps {
            let (x, y) = (r.below(400) as f32, r.below(600) as f32);
            let op = r.below(22);
            let mods = match r.below(6) {
                0 => Mods::SHIFT,
                1 => Mods::CTRL,
                2 => Mods(Mods::SHIFT.0 | Mods::CTRL.0),
                _ => Mods::NONE,
            };
            let before: Vec<String> = fields(&h.app.ui).iter().map(|f| f.text.to_owned()).collect();
            let mut want_preedit: Option<String> = None;
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
                0..=2 => {
                    h.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 + (r.below(3) as u8) });
                    if r.below(2) == 0 {
                        let x2 = r.below(400) as f32;
                        h.post(Event::PointerMove { x: x2, y });
                    }
                    h.post(Event::PointerUp { x, y, button: PointerButton::Left });
                    format!("click {x},{y}")
                }
                3..=5 => {
                    let p = PIECES[r.below(PIECES.len() as u64) as usize];
                    for ch in p.chars() {
                        h.post(Event::Text { ch });
                    }
                    format!("type {p:?}")
                }
                6 => {
                    let p = PIECES[r.below(PIECES.len() as u64) as usize];
                    let p2 = PIECES[r.below(PIECES.len() as u64) as usize];
                    let s = format!("{p}{p2}");
                    let ok = h.paste_with(&s, &mut m);
                    format!("paste {s:?} -> {ok}")
                }
                7 | 8 => {
                    let p = PIECES[r.below(PIECES.len() as u64) as usize];
                    let c = match r.below(4) {
                        0 => Composition::Commit(p),
                        1 => Composition::Cancel,
                        _ => Composition::Preedit(p, None),
                    };
                    if matches!(c, Composition::Preedit(..)) && !p.chars().any(|c| c.is_control() || fulgurite::text::ends_line(c)) {
                        want_preedit = Some(p.to_owned());
                    }
                    let d = format!("compose {c:?}");
                    h.compose(c);
                    d
                }
                9 => {
                    h.post(Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy: (r.below(200) as f32) - 100.0 });
                    "scroll".into()
                }
                10 => {
                    let s = [1.0f32, 1.25, 1.5, 2.0][r.below(4) as usize];
                    h.set_scale(s);
                    format!("scale {s}")
                }
                _ => {
                    let keys = [
                        Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::Backspace, Key::Delete,
                        Key::Enter, Key::PageUp, Key::PageDown, Key::Escape, Key::Char('a'), Key::Tab,
                    ];
                    let k = keys[r.below(keys.len() as u64) as usize];
                    h.hold_mods(mods);
                    h.post(Event::Key { key: k, down: true });
                    h.post(Event::Key { key: k, down: false });
                    format!("key {k:?} mods {}", mods.0)
                }
            }));
            let Ok(desc) = res else {
                bad.push(format!("seed {seed} step {step}: panic posting; last {:?}", &log[log.len().saturating_sub(6)..]));
                break;
            };
            log.push(desc);
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| h.pump_with(&mut m))).is_err() {
                bad.push(format!("seed {seed} step {step}: panic in pump; last {:?}", &log[log.len().saturating_sub(6)..]));
                break;
            }
            h.hold_mods(Mods::NONE);
            let mut viol = vec![];
            for (f, was) in fields(&h.app.ui).iter().zip(&before) {
                if f.text != was {
                    inserts += 1;
                    kinds_typed.insert(f.name);
                }
                if !gb(f.text, f.caret) {
                    viol.push(format!("{} caret {} inside a grapheme of {:?}", f.name, f.caret, f.text));
                }
                if let Some(p) = &f.preedit {
                    match f.text.get(p.clone()) {
                        None => viol.push(format!("{} preedit {p:?} not a range of {:?}", f.name, f.text)),
                        Some(got) => {
                            // A number field maps what it is given (U+2212 to
                            // `-`) and drops the rest, so its range holds what
                            // it kept; the range is still checked above.
                            if let Some(w) = want_preedit.as_ref().filter(|_| f.name != "NumberInput") {
                                composed += 1;
                                if got != w {
                                    viol.push(format!("{} preedit holds {got:?}, composed {w:?}", f.name));
                                }
                            }
                        }
                    }
                }
            }
            if !viol.is_empty() {
                bad.push(format!("seed {seed} step {step}: {viol:?}\n   last ops: {:?}", &log[log.len().saturating_sub(6)..]));
                break;
            }
        }
    }
    println!(
        "sweep: {seeds} seeds x {steps} steps, Complex on the pinned face; {inserts} edits, {composed} compositions checked; kinds edited: {kinds_typed:?}"
    );
    assert!(kinds_typed.len() >= 5, "setup: only {kinds_typed:?} were edited (floor: the five Text kinds)");
    assert!(composed >= 20, "setup: only {composed} compositions checked");
    assert!(bad.is_empty(), "{} bad seeds:\n{}", bad.len(), bad.join("\n"));
}
