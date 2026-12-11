//! **The panic screen** — M36/T36.2 (`docs/plan-panic-recovery.md` §2.3).
//!
//! A display list, checked for what a person reading it needs: every line
//! inside the window (a long message wraps, it does not run off the
//! edge), readable contrast, and the location a person can open. Plus a
//! golden image at two sizes, with `fonts` off (see `golden`).

use fulgurite::cx::{BlockMetrics, TextMeasure};
use fulgurite::display::{Cmd, Color};
use fulgurite_shell::recover::{failure_frame, PanicReport, BODY, DIM, PAGE, TITLE};

fn report() -> PanicReport {
    PanicReport {
        message: "index out of bounds: the len is 4 but the index is 10000, which a handler \
                  passed to a function that trusts its caller about the table it walks"
            .into(),
        location: Some(("crates/fulgurite/src/style.rs".into(), 1147, 18)),
        app_frame: Some(("fixtures/panic-app/src/lib.rs".into(), 136)),
        note: None,
    }
}

fn texts(list: &fulgurite::display::DisplayList) -> Vec<(f32, f32, String, f32)> {
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { rect, text, size, .. } => Some((rect[0], rect[1], list.str_of(*text).to_string(), *size)),
            _ => None,
        })
        .collect()
}

#[test]
fn every_line_fits_the_window_at_two_sizes() {
    for (w, h) in [(480u32, 320u32), (260, 420)] {
        let mut m = BlockMetrics;
        let list = failure_frame(&report(), w, h, 1.0, &mut m);
        let mut rightmost: f32 = 0.0;
        for (x, _, s, px) in texts(&list) {
            rightmost = rightmost.max(x + m.measure(&s, px, f32::INFINITY).w);
        }
        println!("{w}x{h}: {} text lines, rightmost x {rightmost:.1} of width {w}", texts(&list).len());
        assert!(rightmost <= w as f32, "{w}x{h}: a line runs {rightmost:.1} px, past the window's {w}");
    }
}

#[test]
fn the_location_and_the_application_frame_are_on_the_screen() {
    let mut m = BlockMetrics;
    let list = failure_frame(&report(), 480, 320, 1.0, &mut m);
    let all: Vec<String> = texts(&list).into_iter().map(|t| t.2).collect();
    println!("{all:#?}");
    assert!(all.iter().any(|t| t.starts_with("The application")), "no title");
    assert!(all.iter().any(|t| t.contains("style.rs:1147:18")), "no location line");
    assert!(all.iter().any(|t| t.contains("fixtures/panic-app/src/lib.rs:136")), "no application frame");
    assert!(all.iter().any(|t| t.contains("Press R to retry")), "no hint");
}

/// WCAG contrast — the one implementation, `fulgurite_shell::contrast`
/// (M54/T54.5 moved this file's own copy there).
fn contrast(a: Color, b: Color) -> f32 {
    fulgurite_shell::contrast::ratio(a, b)
}

#[test]
fn every_text_colour_reaches_wcag_aa() {
    for (name, c) in [("title", TITLE), ("body", BODY), ("hint", DIM)] {
        let r = contrast(c, PAGE);
        println!("{name}: {r:.2}:1 (AA needs 4.5)");
        assert!(r >= 4.5, "{name} is {r:.2}:1 against the page");
    }
}

#[cfg(not(feature = "fonts"))]
#[test]
fn the_screen_matches_its_golden_image() {
    use fulgurite::Renderer;
    use fulgurite_shell::golden::{compare, Verdict};
    use fulgurite_shell::software::Canvas;
    for (w, h) in [(480u32, 320u32), (260, 420)] {
        let list = failure_frame(&report(), w, h, 1.0, &mut BlockMetrics);
        let mut canvas = Canvas::new(w, h);
        canvas.clear(PAGE);
        canvas.render_scene(fulgurite::Scene::whole(&list, w, h));
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
        // `Match` passes. `Recorded` does NOT: until M43/T43.9 every
        // verdict but `Differs` printed and passed, so a deleted golden was
        // re-recorded and the test went green (I-NEW-4), against
        // `Verdict::is_match`'s own rule. `Updated` happens only under
        // FULGURITE_UPDATE_GOLDENS=1, which is a deliberate re-record.
        match compare(&dir, &format!("panic_screen_{w}x{h}"), &canvas).unwrap() {
            Verdict::Match => println!("{w}x{h}: Match"),
            Verdict::Differs { .. } => panic!("the panic screen at {w}x{h} differs from its golden"),
            Verdict::Recorded(p) => panic!(
                "a first run is not a pass: the panic screen at {w}x{h} had no golden; recorded {} \
                 -- review it, commit it and re-run",
                p.display()
            ),
            v @ Verdict::Updated { .. } => {
                assert_eq!(
                    std::env::var("FULGURITE_UPDATE_GOLDENS").as_deref(),
                    Ok("1"),
                    "a golden was re-recorded without FULGURITE_UPDATE_GOLDENS=1"
                );
                println!("{w}x{h}: {v:?}");
            }
        }
    }
}

/// What `assert_eq!` prints for two 20,000-element vectors: 257,827 bytes
/// in three lines of its own.
fn long_report() -> PanicReport {
    let v: Vec<u32> = (0..20_000).collect();
    let message = format!("assertion `left == right` failed\n  left: {v:?}\n right: {:?}", &v[1..]);
    PanicReport { message, location: Some(("src/main.rs".into(), 12, 9)), app_frame: None, note: None }
}

/// **A long message is cut to the window, and the location and the hint
/// stay on it** — M97/T97.28 (R-k-shell-5, Q10,
/// `docs/results-costs-m97d.md`). The screen wrapped and emitted every
/// line of the message: 2,653 commands at 800 × 600 for the message above,
/// with the location and the hint below the window. The bound: text
/// commands at most what fits, (height − 2 × margin) ÷ the body's line
/// height, every one inside the window, the location and the hint among
/// them, and the cut said in words with the count of the message's own
/// lines not shown (the second and third: the cut is inside `left`).
#[test]
fn a_long_message_is_cut_and_the_location_and_hint_stay_on_screen() {
    let r = long_report();
    for (w, h) in [(800u32, 600u32), (320, 240)] {
        let list = failure_frame(&r, w, h, 1.0, &mut BlockMetrics);
        let all = texts(&list);
        let fits = ((h as f32 - 2.0 * 24.0) / (15.0 * 1.4)).floor() as usize;
        println!(
            "{w}x{h}: {} bytes of message, {} text commands (bound {fits}), last three {:?}",
            r.message.len(),
            all.len(),
            all.iter().rev().take(3).map(|t| t.2.as_str()).collect::<Vec<_>>()
        );
        assert!(all.len() <= fits, "{w}x{h}: {} text commands where {fits} lines fit", all.len());
        for (_, y, s, px) in &all {
            assert!(y + px * 1.4 <= h as f32, "{w}x{h}: `{s}` ends at {} px, below the window's {h}", y + px * 1.4);
        }
        assert!(all.iter().any(|t| t.2 == "at src/main.rs:12:9"), "{w}x{h}: the location is not on the screen");
        assert!(all.iter().any(|t| t.2 == "Press R to retry"), "{w}x{h}: the retry hint is not on the screen");
        assert!(
            all.iter().any(|t| t.2 == "… 2 more lines"),
            "{w}x{h}: the cut is not said, or says the wrong count"
        );
    }
}

/// **A window too short for every line gives way in a fixed order** —
/// M98/T98.32 (R-m-shell-2, Q12). The lines after the message were laid out
/// first and the message got what they left, so at 400 × 160 and 140 the
/// message vanished with no marker (the marker was guarded by `room > 0`),
/// and at 120 the hint ran past the window's bottom.
///
/// The order, as Q12 decided it: the title, the location, the "… N more
/// lines" marker, the hint; each is shown whole or left out, and the
/// message's own lines fill what is left in front of the marker. The
/// expected lines are computed here from the screen's constants (a 24 px
/// margin above and below, the title 22 px and the body 15 px, lines 1.4
/// times their size, a gap of 0.6 body sizes before the message, the
/// location and the hint), not asked of the code, and printed beside what
/// it drew.
#[test]
fn a_short_window_keeps_the_lines_in_priority_order() {
    let r = PanicReport {
        message: "assertion failed: the important part\nleft: 1\nright: 2".into(),
        location: Some(("src/lib.rs".into(), 10, 5)),
        app_frame: None,
        note: None,
    };
    let (margin, title_lh, body_lh, gap) = (24.0f32, 22.0f32 * 1.4, 15.0f32 * 1.4, 15.0f32 * 0.6);
    let message: Vec<&str> = r.message.lines().collect();
    for h in [200u32, 160, 140, 120, 40] {
        // The model: the whole screen if it fits, else the priority order.
        let budget = h as f32 - 2.0 * margin;
        let whole = title_lh + gap + message.len() as f32 * body_lh + 2.0 * (gap + body_lh);
        let mut want: Vec<String> = Vec::new();
        if whole <= budget {
            want.push("The application panicked".into());
            want.extend(message.iter().map(|s| s.to_string()));
            want.push("at src/lib.rs:10:5".into());
            want.push("Press R to retry".into());
        } else {
            let mut rem = budget;
            let mut take = |need: f32| {
                let ok = need <= rem;
                if ok {
                    rem -= need;
                }
                ok
            };
            let title = take(title_lh);
            let location = take(gap + body_lh);
            let marker = take(gap + body_lh);
            let hint = take(gap + body_lh);
            if title {
                want.push("The application panicked".into());
            }
            if marker {
                let extra = (rem / body_lh).floor() as usize;
                let shown = extra.min(message.len() - 1);
                want.extend(message[..shown].iter().map(|s| s.to_string()));
                let more = message.len() - shown;
                want.push(format!("… {more} more line{}", if more == 1 { "" } else { "s" }));
            }
            if location {
                want.push("at src/lib.rs:10:5".into());
            }
            if hint {
                want.push("Press R to retry".into());
            }
        }
        let list = failure_frame(&r, 400, h, 1.0, &mut BlockMetrics);
        let all = texts(&list);
        let got: Vec<String> = all.iter().map(|t| t.2.clone()).collect();
        println!("400x{h} (budget {budget:.1} px, whole screen {whole:.1}): want {want:?}\n           drew {got:?}");
        for (x, y, s, px) in &all {
            let w = BlockMetrics.measure(s, *px, f32::INFINITY).w;
            assert!(
                *x >= 0.0 && *y >= 0.0 && x + w <= 400.0 && y + px * 1.4 <= h as f32,
                "400x{h}: `{s}` at ({x}, {y}) runs past the window"
            );
        }
        assert_eq!(got, want, "400x{h}: the lines shown are not the priority order's");
    }
}

/// **A message breaks where the painter breaks it** — M100/T100.8
/// (R-o-close-9, found by the line-break scan widened to the shell).
/// `wrap` split a message by `str::lines`, which breaks at `\n` alone, so
/// a U+2028, U+2029, VT, FF or NEL stayed inside one wrapped line, which
/// the painter's measurer then broke in two and drew over the line below.
/// Every character `fulgurite::text::ends_line` names, `\r\n` once: the
/// wrap is two lines, and no drawn line of the screen holds a break.
#[test]
fn a_message_breaks_at_every_character_the_line_break_predicate_names() {
    let seps: Vec<String> = (0..=0x10ffffu32)
        .filter_map(char::from_u32)
        .filter(|&c| fulgurite::text::ends_line(c))
        .map(String::from)
        .chain(["\r\n".to_string()])
        .collect();
    let mut bad = Vec::new();
    for sep in &seps {
        let text = format!("one{sep}two");
        let lines = fulgurite_shell::recover::wrap(&text, 1000.0, 14.0, &mut BlockMetrics);
        let mut r = report();
        r.message = text.clone();
        let list = failure_frame(&r, 800, 600, 1.0, &mut BlockMetrics);
        let held: Vec<String> =
            texts(&list).into_iter().map(|t| t.2).filter(|t| t.chars().any(fulgurite::text::ends_line)).collect();
        println!("message one{sep:?}two: wrapped {lines:?} (want [\"one\", \"two\"]); drawn lines holding a break {held:?} (want [])");
        if lines != ["one", "two"] || !held.is_empty() {
            bad.push(format!("{sep:?}: wrapped {lines:?}, drawn with a break {held:?}"));
        }
    }
    assert!(bad.is_empty(), "a panic message did not break where the painter does:\n{}", bad.join("\n"));
}
