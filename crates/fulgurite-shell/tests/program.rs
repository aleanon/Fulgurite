//! **One description, one path** — M32/T32.0 (`docs/plan-program.md`).
//!
//! `Program::host` is the function the window drives *and* the function
//! every headless frame is rendered from. These tests go through it, not
//! around it, and each assertion names the property it would lose.

use fulgurite::display::Color;
use fulgurite::event::App;
use fulgurite::prelude::*;
use fulgurite::deferred::Descriptor;
use fulgurite::spawn::{Immediate, Job};
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite_shell::program::{application, Program};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("panel")]
    panel: Fixed,
}

#[derive(Default)]
struct Sheet1 {
    ui: Ui,
    /// What the boot was given — a captured argument.
    width: f32,
    landed: Vec<u64>,
}

impl App for Sheet1 {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    type Tree = Ui;
    type Msg = u64;
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
    fn apply(this: &mut Self, m: u64) -> bool {
        this.landed.push(m);
        true
    }
}

const MARK: Color = Color(0x12, 0x9a, 0x5e, 0xff);

/// A rule nothing else sets, sized by what the boot captured, so both the
/// sheet and the boot's argument are visible in one resolved node.
fn sheet(app: &Sheet1) -> Vec<Rule> {
    vec![Rule::new(
        Selector::Id("panel"),
        Patch::new().background(MARK).width(Length::Fixed(app.width)).height(Length::Fixed(20.0)),
    )]
}

fn panel(h: &Host<Sheet1>) -> (Color, f32) {
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "panel").expect("#panel");
    (h.states[i].bg, h.states[i].size.w)
}

fn program(width: f32) -> Program<Sheet1> {
    // A capturing boot: `width` comes from outside, as showcase's argv
    // entry does. The prototype refused this; boot is cold (plan §2.1).
    application(move || Sheet1 { width, ..Sheet1::default() }).size(200, 100).style(sheet)
}

#[test]
fn the_host_a_program_builds_is_styled_by_the_program() {
    let mut host: Host<Sheet1> = program(73.0).host();
    host.pump();
    let (bg, w) = panel(&host);
    println!("panel bg {bg:?} (rule {MARK:?}), width {w} (boot captured 73)");
    assert_eq!(
        bg, MARK,
        "M32: `Program::host` must install the program's sheet — it is the only place a \
         sheet comes from, so a host without it is unstyled everywhere"
    );
    assert_eq!(w, 73.0, "the captured boot argument must reach the application");
}

/// **The control**: the same application built around `host()`. Unstyled
/// — which is what every headless frame path was before M32, and why a
/// byte-identity gate over them could not see the window lose its sheet.
#[test]
fn a_host_built_around_the_program_is_not_styled_by_it() {
    let mut host: Host<Sheet1> = Host::new(Sheet1 { width: 73.0, ..Sheet1::default() }, 200, 100);
    host.pump();
    let (bg, _) = panel(&host);
    assert_ne!(bg, MARK, "if this matched, something other than `host()` installs the sheet");
}

/// `adopt` re-asks the program's sheet of the *new* application.
#[test]
fn adopting_an_application_re_asks_the_programs_sheet() {
    let mut host: Host<Sheet1> = program(73.0).host();
    host.pump();
    host.adopt(Sheet1 { width: 41.0, ..Sheet1::default() });
    host.pump();
    let (bg, w) = panel(&host);
    println!("after adopt: bg {bg:?}, width {w} (new application wants 41)");
    assert_eq!(w, 41.0, "the sheet was not re-asked of the adopted application");
    assert_eq!(bg, MARK);
}

fn double(d: Descriptor, tx: &fulgurite::inbox::Sender<u64>) {
    let _ = tx.send(d.payload * 2);
}

/// A boot may return jobs — iced's `(State, Task)`. They wait for a
/// spawner, because `host()` runs before a window installs one.
#[test]
fn a_boots_jobs_start_when_a_spawner_is_installed() {
    const JOB: Job<u64> =
        Job { desc: Descriptor { kind: 1, step: 0, payload: 21 }, job: double, on_fail: None, long: false };
    let p: Program<Sheet1> = application(|| (Sheet1::default(), vec![JOB]));
    let mut host: Host<Sheet1> = p.host();
    assert_eq!(host.held_jobs(), 1, "the boot's job must be held, not refused");
    assert_eq!(host.unspawned(), 0, "held is not refused");
    host.pump();
    assert!(host.app.landed.is_empty(), "nothing can run without a spawner");

    host.set_spawner(Box::new(Immediate));
    assert_eq!(host.held_jobs(), 0, "installing a spawner starts what was held");
    host.pump();
    assert_eq!(host.app.landed, vec![42], "the boot's job ran and its result was applied");
}

/// A title is a constant or a function of the state.
#[test]
fn a_title_may_be_a_function_of_the_state() {
    let p = program(10.0).title(|a: &Sheet1| format!("w={}", a.width));
    let host: Host<Sheet1> = p.host();
    assert_eq!(p.title_of(&host.app), "w=10");
    let q = program(10.0).title("fixed");
    assert_eq!(q.title_of(&host.app), "fixed");
}

/// **`Program::shaping` reaches the session and its canvas** — M81/T81.4
/// (`docs/plan-shaped-paint.md`). A program with `.shaping(Complex)` and a
/// Hebrew label, through `Local` and an `Offscreen` built from the
/// session's own `Session::font_source`: the label's band must equal a direct
/// `Canvas` render on a `Complex` stack and differ from a `Basic` one.
/// Needs a system face with Hebrew; skips without one unless
/// `FULGURITE_REQUIRE_FONTS=1`.
#[cfg(all(feature = "truetype", feature = "shaping"))]
mod complex {
    use super::*;
    use fulgurite::display::Cmd;
    use fulgurite::{App as DeriveApp, StaticTree};
    use fulgurite_shell::session::{Crashing, Local, Offscreen, Screen, Session};
    use fulgurite_shell::software::Canvas;
    use fulgurite_shell::fonts::Shaping;
    use fulgurite_shell::text::{FontMetrics, FontStack};

    const W: u32 = 360;
    const H: u32 = 80;
    const HEBREW: &str = "שלום עולם";

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct HeUi {
        #[widget_id("he")]
        he: Label<String>,
    }

    #[derive(DeriveApp, Default)]
    struct He {
        #[tree]
        ui: HeUi,
    }

    fn boot() -> He {
        let mut a = He::default();
        a.ui.he.set(HEBREW.to_owned());
        a
    }

    fn described(shaping: Shaping) -> Program<He> {
        application(boot)
            .size(W, H)
            .style(|_: &He| vec![Rule::new(Selector::Id("he"), Patch::new().font_size(32.0))])
            .shaping(shaping)
    }

    fn label(states: &[fulgurite::NodeState]) -> [f32; 4] {
        let i = fulgurite::style::index_of_wid(<HeUi as Widget>::SUB_TABLE, "he").expect("#he");
        let s = &states[i];
        [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h]
    }

    /// The label's band: every row its box covers, across the canvas.
    fn band(pixels: &[u8], r: [f32; 4]) -> Vec<u8> {
        let (y0, y1) = (r[1].floor().max(0.0) as usize, (r[3].ceil() as usize).min(H as usize));
        pixels[y0 * W as usize * 4..y1 * W as usize * 4].to_vec()
    }

    fn differing(a: &[u8], b: &[u8]) -> usize {
        assert_eq!(a.len(), b.len(), "bands of different heights");
        a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(p, q)| p != q).count()
    }

    /// Through the session, as a window or a headless drive renders.
    fn through_session(shaping: Shaping) -> (Shaping, [f32; 4], Vec<u8>, bool) {
        let mut s = Local::from_program(described(shaping), Crashing);
        let mut screen = Offscreen::for_session(W, H, &mut s);
        s.frame(0.0, W, H);
        s.frame(0.0, W, H);
        let page = s.page();
        screen.present(&mut s, page);
        let list = &s.host.list;
        let has_text = list.cmds.iter().any(|c| matches!(c, Cmd::Text { text, .. } if list.str_of(*text) == HEBREW));
        let r = label(&s.host.states);
        (s.font_source().shaping, r, screen.canvas.pixels.clone(), has_text)
    }

    /// By hand: one stack in `shaping`, a measurer and a canvas from it.
    fn direct(stack: &FontStack, shaping: Shaping) -> ([f32; 4], Vec<u8>) {
        let stack = stack.clone().with_shaping(shaping);
        let p = described(Shaping::Basic);
        let page = p.page;
        let mut host: Host<He> = p.host();
        let mut m = FontMetrics::new(stack.clone());
        host.pump_with(&mut m);
        host.pump_with(&mut m);
        let mut c = Canvas::with_font(W, H, &stack);
        c.clear(page);
        host.render(&mut c);
        (label(&host.states), c.pixels)
    }

    #[test]
    fn a_complex_program_is_measured_and_drawn_shaped() {
        let Some(stack) = FontStack::system() else {
            assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but no system face");
            println!("no system face -- skipped");
            return;
        };
        let (mode, r, session_px, has_text) = through_session(Shaping::Complex);
        let (rc, complex_px) = direct(&stack, Shaping::Complex);
        let (rb, basic_px) = direct(&stack, Shaping::Basic);
        println!("session: Session::font_source().shaping {mode:?}, label {r:?}; direct Complex label {rc:?}, Basic label {rb:?}");
        assert!(has_text, "setup: the session's list holds no Cmd::Text with {HEBREW:?}");
        let band_s = band(&session_px, r);
        let to_complex = differing(&band_s, &band(&complex_px, r));
        let to_basic = differing(&band_s, &band(&basic_px, r));
        let ink = band_s.chunks_exact(4).filter(|p| p[0] < 128).count();
        println!(
            "label band {} px, {ink} inked: session vs direct Complex {to_complex} differing (bound 0), \
             vs direct Basic {to_basic} differing (bound > 0)",
            band_s.len() / 4
        );
        assert!(ink > 0, "setup: the label inked nothing");
        assert!(to_basic > 0, "the session's frame equals a Basic render: the program's mode never reached it");
        assert_eq!(to_complex, 0, "the session's frame is not a Complex stack's render of the label");
        assert_eq!(r, rc, "the session laid the label out in another box than a Complex stack measures");
        assert_eq!(mode, Shaping::Complex, "the session does not report its program's `Shaping::Complex`");
    }

    /// The accept direction: a program that does not ask for `Complex`
    /// renders exactly as a `Basic` stack does.
    #[test]
    fn a_basic_program_is_drawn_as_before() {
        let Some(stack) = FontStack::system() else {
            assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but no system face");
            println!("no system face -- skipped");
            return;
        };
        let (mode, r, session_px, _) = through_session(Shaping::Basic);
        let (_, basic_px) = direct(&stack, Shaping::Basic);
        let d = differing(&band(&session_px, r), &band(&basic_px, r));
        println!("Basic program: Session::font_source().shaping {mode:?}; session vs direct Basic {d} differing (bound 0)");
        assert_eq!(mode, Shaping::Basic);
        assert_eq!(d, 0);
    }
}

// ---- the seams reach the program: M92/T92.32 (R-g-trait-7) ----------------

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use fulgurite::spawn::{Queued, Spawner};

/// A spawner of the application's own: it counts, and hands the job to
/// the queue it wraps. **A wrapper**, which is what a program's spawner
/// usually is, so it is also the second implementation of the seam
/// outside the crate that defines it (plan §1 rule 4).
struct Counted {
    spawns: Arc<AtomicUsize>,
    inner: Queued<u64>,
}

impl Spawner<u64> for Counted {
    fn spawn(&mut self, job: Job<u64>, tx: fulgurite::inbox::Sender<u64>) {
        self.spawns.fetch_add(1, Ordering::SeqCst);
        self.inner.spawn(job, tx);
    }
    // Required since T92.32. Under the provided body this wrapper held
    // its jobs forever: "0 of 3 results landed".
    fn run_pending(&mut self) -> usize {
        Spawner::run_pending(&mut self.inner)
    }
}

const JOBS: usize = 3;

fn job(payload: u64) -> Job<u64> {
    Job { desc: Descriptor { kind: 1, step: 0, payload }, job: double, on_fail: None, long: false }
}

/// A program whose boot returns [`JOBS`] jobs and whose spawner counts.
fn counted(spawns: &Arc<AtomicUsize>, made_with: &Arc<AtomicUsize>) -> Program<Sheet1> {
    let (spawns, made_with) = (Arc::clone(spawns), Arc::clone(made_with));
    application(|| (Sheet1::default(), (1..=JOBS as u64).map(job).collect::<Vec<_>>())).workers(1, 0).spawner(move |w| {
        made_with.store(w.pool * 10 + w.long, Ordering::SeqCst);
        Box::new(Counted { spawns: Arc::clone(&spawns), inner: Queued::default() })
    })
}

/// **A headless `Program` host with a counting spawner sees N spawns for
/// N jobs** — the task's Show. Until T92.32 `Program` had no method to
/// take one: the seam stopped at `Host::set_spawner`, a headless host
/// held its boot's jobs, and a session installed the thread pool.
///
/// Shown red by dropping the install from `Program::host`: "0 spawns
/// for 3 jobs (bound 3)", with all three still held.
#[test]
fn a_programs_spawner_sees_every_job_of_a_headless_host() {
    let (spawns, made_with) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(usize::MAX)));
    let mut host: Host<Sheet1> = counted(&spawns, &made_with).host();
    let seen = spawns.load(Ordering::SeqCst);
    println!(
        "headless host: {seen} spawns for {JOBS} jobs (bound {JOBS}); {} still held (want 0); the maker was handed caps {} (want 10: pool 1, long 0)",
        host.held_jobs(),
        made_with.load(Ordering::SeqCst)
    );
    assert_eq!(seen, JOBS, "{seen} spawns for {JOBS} jobs (bound {JOBS})");
    assert_eq!(host.held_jobs(), 0, "the boot's jobs were not handed to the program's spawner");
    assert_eq!(made_with.load(Ordering::SeqCst), 10, "the maker was not handed `Program::workers`' caps");
    assert!(host.has_spawner());

    // Queued, so nothing has run: the program decides when.
    host.pump();
    assert!(host.app.landed.is_empty(), "setup: a queued job ran before it was asked to");
    let ran = host.run_pending_jobs();
    host.pump();
    println!("run_pending ran {ran} (want {JOBS}); {} of {JOBS} results landed: {:?}", host.app.landed.len(), host.app.landed);
    assert_eq!(ran, JOBS, "the wrapper did not forward `run_pending` to the queue it wraps");
    assert_eq!(host.app.landed, vec![2, 4, 6], "{} of {JOBS} results landed", host.app.landed.len());
}

/// A retention of the test's own, so "the session runs on the program's
/// retention" is a count and not a type the compiler was told: it
/// forwards everything to `Incremental` and counts the frames it ended.
/// The second implementation of that seam above `Host`.
#[cfg(feature = "truetype")]
mod on_a_session {
    use super::*;
    use fulgurite::display::Rect;
    use fulgurite::retain::{Damage, Incremental, Retention};
    use fulgurite_shell::session::{Crashing, Local, Session};

    static FINISHED: AtomicUsize = AtomicUsize::new(0);

    #[derive(Default)]
    struct Tallied(Incremental);

    impl Retention for Tallied {
        fn observe(&mut self, hash: u64, ink: Rect) {
            self.0.observe(hash, ink)
        }
        fn observe_dep(&mut self, src: Rect) {
            self.0.observe_dep(src)
        }
        fn finish(&mut self) -> Damage {
            FINISHED.fetch_add(1, Ordering::SeqCst);
            self.0.finish()
        }
        fn take_damage_for_age(&mut self, age: u8) -> Damage {
            self.0.take_damage_for_age(age)
        }
        fn reset(&mut self) {
            self.0.reset()
        }
        fn still(&mut self) -> Damage {
            self.0.still()
        }
    }

    /// **A session booted from a program runs on the program's spawner
    /// and the program's retention.** `Local` was written over
    /// `Incremental` and installed the pool unconditionally
    /// (R-g-trait-7).
    ///
    /// Shown red by having the session install the pool whatever the
    /// host holds: the three jobs went to the program's queue, which the
    /// pool then replaced, so "0 of 3 results landed". The retention
    /// cannot be shown red by an injection: a `Local` over another one
    /// is a different type and does not compile, which is the point of
    /// carrying it as a parameter. Before T92.32 the red was that
    /// `Program::retention` did not exist.
    #[test]
    fn a_session_runs_on_the_programs_spawner_and_retention() {
        let (spawns, made_with) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let program = counted(&spawns, &made_with).style(sheet).retention::<Tallied>();
        let mut s = Local::from_program(program, Crashing);
        assert_eq!(spawns.load(Ordering::SeqCst), JOBS, "setup: the boot's jobs reached the program's spawner");

        let before = FINISHED.load(Ordering::SeqCst);
        s.frame(0.0, 200, 100);
        let ran = s.host.run_pending_jobs();
        s.frame(0.0, 200, 100);
        let finished = FINISHED.load(Ordering::SeqCst) - before;
        println!(
            "session: run_pending ran {ran} (want {JOBS}); {} of {JOBS} results landed; the program's retention ended {finished} frames (bound >= 2)",
            s.host.app.landed.len()
        );
        assert_eq!(ran, JOBS, "the session replaced the program's spawner: its queue is gone");
        assert_eq!(s.host.app.landed, vec![2, 4, 6], "{} of {JOBS} results landed", s.host.app.landed.len());
        assert!(finished >= 2, "the session's frames did not end on the program's retention ({finished} of 2)");
    }
}
