//! **Markup inside a link's or an image's target is part of the target**
//! — M95/T95.5 (R-i-text-7).
//!
//! `scan_images` found images anywhere in a line, a link's target
//! included, while the word walk jumps over a link's target in one step;
//! the image found there was never opened, the image cursor stalled on
//! it, and every later image on the line was drawn as its literal markup
//! while `image_resolved` answered true. The twin is a link inside an
//! image's target, which `scan_links` found the same way: the link cursor
//! stalled, and a later link on the line was drawn as literal markup.
//!
//! Both scanners now walk the line the same way, leftmost first: a link
//! or an image is skipped whole by the other, so neither finds markup
//! inside the other's target.

use fulgurite::{App as DeriveApp, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::{ImageRef, Markdown};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("md")]
    md: Markdown,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn laid_out(src: &str) -> Host<App> {
    let mut app = App::default();
    app.ui.md = Markdown::new(src);
    let mut h: Host<App> = Host::new(app, 600, 200);
    h.app.ui.md.set_images(&[ImageRef {
        name: "logo",
        id: fulgurite::display::ImageId(7),
        size: fulgurite::Size { w: 32.0, h: 32.0 },
    }]);
    h.pump();
    h
}

fn words(h: &Host<App>) -> Vec<String> {
    let r = h.app.ui.md.rich();
    (0..r.spans().len()).map(|k| r.span_str(k).to_owned()).collect()
}

#[test]
fn an_image_after_one_inside_a_link_target_is_drawn() {
    let h = laid_out("see [docs](x![y](z)) and ![logo](logo)");
    let md = &h.app.ui.md;
    let logo = (0..md.image_count()).find(|&n| md.image_alt(n) == Some("logo"));
    let w = words(&h);
    println!(
        "images {}, links {}, logo at {logo:?}, rect {:?}; spans {w:?}",
        md.image_count(),
        md.link_count(),
        logo.and_then(|n| md.image_rect(n))
    );
    let n = logo.expect("the logo is not an image at all");
    assert!(md.image_resolved(n), "setup: the logo did not resolve");
    assert!(md.image_rect(n).is_some(), "the logo resolved and was not drawn");
    assert!(!w.iter().any(|s| s.contains("![logo]")), "the logo was drawn as its markup: {w:?}");
    assert_eq!(md.image_count(), 1, "markup inside the link's target was counted as an image");
    assert_eq!(md.link_count(), 1);
}

#[test]
fn a_link_after_one_inside_an_image_target_is_a_link() {
    let src = "![a](x[b](c)) and [next](n)";
    let h = laid_out(src);
    let md = &h.app.ui.md;
    let w = words(&h);
    let texts: Vec<String> = (0..md.link_count()).map(|n| md.link_text(n)).collect();
    let target = fulgurite_widgets::rich::link_target(src, md.link_count().saturating_sub(1));
    println!("links {texts:?}, last target {target:?}; spans {w:?}");
    assert!(!w.iter().any(|s| s.contains("[next]") || s.contains("(n)")), "the link was drawn as its markup: {w:?}");
    assert_eq!(texts, vec!["next".to_owned()], "markup inside the image's target was counted as a link");
    assert_eq!(target, Some("n"), "the handler's lookup disagrees with the parsed link");
}

/// The other direction: links and images side by side, and a resolved
/// image followed by a link, still parse as they did.
#[test]
fn plain_links_and_images_still_parse() {
    let src = "a [one](u1) ![logo](logo) [two](u2) ![alt](missing)";
    let h = laid_out(src);
    let md = &h.app.ui.md;
    let texts: Vec<String> = (0..md.link_count()).map(|n| md.link_text(n)).collect();
    assert_eq!(texts, vec!["one".to_owned(), "two".to_owned()]);
    assert_eq!(md.image_count(), 2);
    assert!(md.image_rect(0).is_some());
    assert_eq!(md.image_alt(1), Some("alt"));
    assert!(!md.image_resolved(1));
    assert_eq!(fulgurite_widgets::rich::link_target(src, 1), Some("u2"));
}
