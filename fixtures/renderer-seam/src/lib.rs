//! **A renderer that is not the framework's, and a program whose window
//! it draws** — M92/T92.46 (R-g-trait-12).
//!
//! [`Flat`] is written against two traits and nothing else of the
//! renderers: the core's [`Renderer`], which hands it a frame as a
//! [`Scene`], and the shell's [`Raster`], which lets a window show the
//! memory it draws into. It is a toy on purpose. It fills rects without
//! rounding them, draws text as the lent painter's coverage, and stamps
//! an image as one flat colour; what it must get right is the seam: it
//! redraws the damage and nothing else, clears to the page it is handed,
//! and uses the resources the scene lends.
//!
//! [`program`] is the smallest application with something to click, and
//! opens its window on a `Flat` through `Program::renderer_with`.

use fulgurite::display::{Cmd, Color, Rect, Renderer, Scene};
use fulgurite::prelude::*;
use fulgurite::text::{pen_of, TextPaint};
use fulgurite_shell::backend::Raster;
use fulgurite_shell::program::{application, Program};
use fulgurite_widgets::prelude::*;

/// The page the window clears to, and the headless shot with it.
pub const PAGE: Color = Color(244, 244, 240, 255);
/// The window's size, logical.
pub const SIZE: (u32, u32) = (320, 160);

/// What the last scene handed over, for the tests: the seam is what is
/// being held, so the renderer says what it saw of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    pub regions: u32,
    /// Pixels inside the regions: what the scene asked to be redrawn.
    pub damaged_px: u64,
    pub page: Option<Color>,
    pub images: bool,
    pub text: bool,
    /// Glyphs whose coverage was drawn.
    pub glyphs: u32,
}

/// A renderer into RGBA8 memory of its own.
#[derive(Default)]
pub struct Flat {
    width: u32,
    height: u32,
    pub pixels: Vec<u8>,
    /// How many scenes it has drawn.
    pub scenes: u32,
    pub last: Seen,
}

impl Flat {
    pub fn new(width: u32, height: u32) -> Self {
        let mut f = Flat::default();
        Raster::resize(&mut f, width, height);
        f
    }

    /// Source-over of `c` at `cov`/255 into the pixels of `r` inside
    /// `clip`; both in whole pixels.
    fn fill(&mut self, r: [i64; 4], clip: [i64; 4], c: Color, cov: u8) {
        let (x0, y0) = (r[0].max(clip[0]).max(0), r[1].max(clip[1]).max(0));
        let (x1, y1) = (r[2].min(clip[2]).min(self.width as i64), r[3].min(clip[3]).min(self.height as i64));
        let a = c.3 as u32 * cov as u32 / 255;
        if a == 0 {
            return;
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let i = ((y * self.width as i64 + x) * 4) as usize;
                for (k, s) in [c.0, c.1, c.2].into_iter().enumerate() {
                    let d = self.pixels[i + k] as u32;
                    self.pixels[i + k] = ((s as u32 * a + d * (255 - a) + 127) / 255) as u8;
                }
                self.pixels[i + 3] = 255;
            }
        }
    }
}

/// A rect's pixels: every one it touches, as the software canvas counts
/// them.
fn px(r: Rect) -> [i64; 4] {
    [r[0].floor() as i64, r[1].floor() as i64, r[2].ceil() as i64, r[3].ceil() as i64]
}

fn meet(a: [i64; 4], b: [i64; 4]) -> [i64; 4] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

impl Renderer for Flat {
    fn render_scene(&mut self, mut scene: Scene<'_>) {
        self.scenes += 1;
        let mut seen =
            Seen { page: scene.page, images: scene.images.is_some(), text: scene.text.is_some(), ..Seen::default() };
        let viewport = [0.0, 0.0, self.width as f32, self.height as f32];
        for area in scene.damage.regions(viewport) {
            let area = px(area);
            seen.regions += 1;
            seen.damaged_px += ((area[2] - area[0]).max(0) * (area[3] - area[1]).max(0)) as u64;
            if let Some(page) = scene.page {
                self.fill(area, area, Color(page.0, page.1, page.2, 255), 255);
            }
            // The damage is the outermost clip and is never popped.
            let mut clips = vec![area];
            for cmd in &scene.list.cmds {
                let clip = *clips.last().unwrap_or(&area);
                match cmd {
                    Cmd::PushClip { rect } => clips.push(meet(clip, px(*rect))),
                    Cmd::PopClip => {
                        if clips.len() > 1 {
                            clips.pop();
                        }
                    }
                    Cmd::Rect { rect, color } | Cmd::RoundedRect { rect, color, .. } => {
                        self.fill(px(*rect), clip, *color, 255)
                    }
                    Cmd::Image { rect, id, tint, frame } => {
                        // One flat colour: the store's first pixel, or the
                        // tint when no store holds the id.
                        let first = scene.images.and_then(|s| s.image(*id, *frame)).and_then(|(_, _, p)| {
                            p.get(..4).map(|p| Color(p[0], p[1], p[2], p[3]))
                        });
                        if let Some(c) = first.or((tint.3 != 0).then_some(*tint)) {
                            self.fill(px(*rect), clip, c, 255);
                        }
                    }
                    Cmd::Text { rect, text, size, weight, line_height, look, color } => {
                        let Some(paint) = scene.text.as_deref_mut() else { continue };
                        let clip = meet(clip, px(*rect));
                        let s = scene.list.str_of(*text);
                        // The placements are the painter's until its next
                        // call, so they are copied before coverage is asked.
                        let placed = paint.place(s, *size, *weight, *line_height, *look, rect[2] - rect[0]).0.to_vec();
                        for p in &placed {
                            let pen = pen_of(rect[0] + p.x, p);
                            let (gx, gy) = (pen.x as i64, (rect[1] + p.y).round() as i64);
                            let mut cells: Vec<(i64, i64, u8)> = Vec::new();
                            paint.coverage(pen.key, &mut |w, h, cov| {
                                for y in 0..h as i64 {
                                    for x in 0..w as i64 {
                                        let c = cov[(y * w as i64 + x) as usize];
                                        if c != 0 {
                                            cells.push((gx + x, gy + y, c));
                                        }
                                    }
                                }
                            });
                            seen.glyphs += u32::from(!cells.is_empty());
                            for (x, y, c) in cells {
                                self.fill([x, y, x + 1, y + 1], clip, *color, c);
                            }
                        }
                    }
                    // A toy: everything else draws nothing.
                    _ => {}
                }
            }
        }
        self.last = seen;
    }
}

// ANCHOR: raster
impl Raster for Flat {
    fn resize(&mut self, width: u32, height: u32) -> bool {
        if (self.width, self.height) == (width, height) {
            return false;
        }
        (self.width, self.height) = (width, height);
        self.pixels = vec![0; width as usize * height as usize * 4];
        true
    }

    fn rgba(&self) -> (u32, u32, &[u8]) {
        (self.width, self.height, &self.pixels)
    }
}
// ANCHOR_END: raster

/// A count and a button that raises it.
#[derive(DeriveApp)]
pub struct Counter {
    #[tree]
    pub ui: Ui,
    #[bind(ui.value, "clicked {} times")]
    pub count: i64,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
pub struct Ui {
    #[widget_id("value")]
    pub value: Label<String>,
    #[widget_id("inc")]
    pub button: Button<Counter>,
}

/// The program, opening at `count`, **drawn by a [`Flat`]**.
// ANCHOR: program
pub fn program(count: i64) -> Program<Counter> {
    application(move || {
        let mut app = Counter { ui: Ui::default(), count };
        app.ui.button.label = "click me";
        app.ui.button.on_click = Some(|c: &mut Counter, _: &EventCtx| c.count += 1);
        app
    })
    .title("renderer-seam")
    .size(SIZE.0, SIZE.1)
    .page(PAGE)
    .renderer_with(|target| Some(Box::new(Flat::new(target.width, target.height))))
}
// ANCHOR_END: program

/// One headless frame of [`program`] at `count`, drawn whole by a
/// [`Flat`] with a painter of the program's own fonts: what its window
/// shows before anything points at it. RGBA8.
pub fn headless(count: i64) -> (u32, u32, Vec<u8>) {
    use fulgurite_shell::fonts::Fonts;
    use fulgurite_shell::text::{FontMetrics, FontStack};
    let p = program(count);
    let font = FontStack::shared(&p.font_source(), fulgurite_shell::program::stderr_diagnostic);
    let mut metrics = font.as_deref().cloned().map(FontMetrics::new);
    let mut paint: Option<Box<dyn TextPaint + Send + Sync>> = font.as_deref().map(|f| f.painter());
    let mut host = p.host::<fulgurite::retain::Rebuild, fulgurite::Everything>();
    for _ in 0..2 {
        match metrics.as_mut() {
            Some(m) => {
                host.pump_with(m);
            }
            None => {
                host.pump();
            }
        }
    }
    let mut flat = Flat::new(SIZE.0, SIZE.1);
    flat.render_scene(Scene {
        page: Some(PAGE),
        text: fulgurite::display::lend_text(paint.as_deref_mut()),
        ..Scene::whole(&host.list, SIZE.0, SIZE.1)
    });
    (SIZE.0, SIZE.1, flat.pixels)
}
