//! **The test hooks a window reads from its environment** — M92/T92.25
//! (R-g-api-14).
//!
//! Seven variables drive a window from outside for this repository's
//! gates: one headless frame instead of a window, its per-stage cost, where
//! the window opens, whether it takes focus, the display scale it lays out
//! at, and a count of frames after which it exits ([`VARS`]; the seventh,
//! `FULGURITE_FRAME_REPORT`, was still read by every window until
//! M92/T92.96, R-g-close-45). Until T92.25 every window read them, a shipped release
//! one included: `FULGURITE_SHOT=x.ppm` made any application write a file
//! and exit 0 without opening, and the PPM writer and the stage profiler
//! were linked into every window binary.
//!
//! They are behind the `test-hooks` feature now, which the `agent` feature
//! turns on. **A build without it refuses to start when one of them is
//! set**, naming the variable ([`RunError::TestHook`](crate::RunError)),
//! and does not ignore it: a gate that set `FULGURITE_SCALE=2` against
//! such a build would otherwise run at scale 1 and pass, which is the
//! defect M91's R-scripts-gates-3 was. `FULGURITE_BACKEND` is not one of
//! them. It is the end user's switch and every build reads it.

/// The seven variables, in the order a refusal looks for them.
/// `scripts/release_window_shape.sh` reads this list from here, so a
/// variable added to it is refused end to end without a second edit.
pub const VARS: [&str; 7] = [
    "FULGURITE_SHOT",
    "FULGURITE_PROFILE",
    "FULGURITE_PROFILE_CLICK",
    "FULGURITE_WINDOW_POS",
    "FULGURITE_WINDOW_INACTIVE",
    "FULGURITE_SCALE",
    "FULGURITE_FRAME_REPORT",
];

/// The first of [`VARS`] that `set` says is in the environment. Set and
/// empty counts: the variable was put there for a window to read.
pub(crate) fn first_set(set: impl Fn(&str) -> bool) -> Option<&'static str> {
    VARS.into_iter().find(|name| set(name))
}

/// The hook this build cannot honour: the first of [`VARS`] the process's
/// environment holds, in a build without `test-hooks`. `None` in a build
/// with the feature, whatever is set.
pub(crate) fn refused() -> Option<&'static str> {
    if cfg!(feature = "test-hooks") {
        return None;
    }
    first_set(|name| std::env::var_os(name).is_some())
}

/// **A forced display scale** — `FULGURITE_SCALE=k`, for the live drives
/// (M91/T91.59, `docs/plan-review-fixes-26ff183.md`).
///
/// The scale-2 leg of `widget_drive.sh` (M57/D6) asked winit for scale 2
/// with `WINIT_X11_SCALE_FACTOR=2`, and **under Xephyr winit ignores it**:
/// the window came up at 1.0, so every CI run's "scale 2" pass ran at
/// scale 1 and compared nothing it claimed to. Wayland ignores that
/// variable too. This one is the window's own, so it holds on any server:
/// the session lays out at `k`, the window is opened at the program's
/// logical size times `k` in physical pixels, and a `ScaleFactorChanged`
/// keeps `k`. `None` when unset, unparsable, or not a finite value above
/// zero, and then the monitor's scale applies as before. Always `None` in
/// a build without `test-hooks`, which does not start with the variable
/// set ([`refused`]).
pub(crate) fn forced_scale() -> Option<f32> {
    #[cfg(feature = "test-hooks")]
    {
        static FORCED: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
        *FORCED.get_or_init(|| parse_scale(std::env::var("FULGURITE_SCALE").ok().as_deref()))
    }
    #[cfg(not(feature = "test-hooks"))]
    None
}

/// **Exit after N frames** — `FULGURITE_FRAME_REPORT=N`: print how many
/// frames were drawn and journaled, and exit 0. The diagnostic M48/T48.12's
/// gate reads (`tests/agent_transport.rs`), since a window with no
/// endpoint has nothing else to ask. Always `None` in a build without
/// `test-hooks`, which does not start with the variable set ([`refused`]).
pub(crate) fn frame_report() -> Option<u64> {
    #[cfg(feature = "test-hooks")]
    {
        std::env::var("FULGURITE_FRAME_REPORT").ok().and_then(|v| v.parse().ok())
    }
    #[cfg(not(feature = "test-hooks"))]
    None
}

/// [`forced_scale`]'s parse, apart so a test can ask it.
#[cfg(any(feature = "test-hooks", test))]
pub(crate) fn parse_scale(v: Option<&str>) -> Option<f32> {
    let k: f32 = v?.trim().parse().ok()?;
    (k.is_finite() && k > 0.0).then_some(k)
}

/// **Where a window opens, and whether it takes focus** — for the live
/// drives, which open a window per pass on a desktop someone may be
/// reading. `FULGURITE_WINDOW_POS=x,y` asks for that position in physical
/// screen pixels (a monitor's origin, as xrandr reports it), and
/// `FULGURITE_WINDOW_INACTIVE=1` asks not to be activated on opening.
/// Both are requests: the window manager decides. `step` is how far right
/// and down of the position this window opens (M89/T89.3: 40 px for each
/// later key, so a second window does not land exactly on the first).
#[cfg(feature = "test-hooks")]
pub(crate) fn place(mut attrs: winit::window::WindowAttributes, step: i32) -> winit::window::WindowAttributes {
    if let Some((x, y)) = std::env::var("FULGURITE_WINDOW_POS").ok().and_then(|v| {
        let (x, y) = v.split_once(',')?;
        Some((x.trim().parse::<i32>().ok()?, y.trim().parse::<i32>().ok()?))
    }) {
        attrs = attrs.with_position(winit::dpi::PhysicalPosition::new(x + step, y + step));
    }
    if std::env::var("FULGURITE_WINDOW_INACTIVE").as_deref() == Ok("1") {
        attrs = attrs.with_active(false);
    }
    attrs
}

/// A build without `test-hooks` places nothing.
#[cfg(not(feature = "test-hooks"))]
pub(crate) fn place(attrs: winit::window::WindowAttributes, _step: i32) -> winit::window::WindowAttributes {
    attrs
}

/// Render one frame headlessly and write it as a PPM — `FULGURITE_SHOT` —
/// and with `FULGURITE_PROFILE` set, profile it.
///
/// Two pumps, as every example's own `--shot` does: the first teaches a
/// scroller how far its content goes, the second is the frame.
///
/// **With the program's faces in its mode** (`Program::font_source`;
/// M81/T81.4, M92/T92.10), as the window's own stack is, so a shot of a
/// program that ships a face, or of a `Complex` one, is the frame its
/// window draws: `font` is the object the window would lend, from the
/// program's lender when it names one (M92/T92.26).
#[cfg(feature = "test-hooks")]
pub(crate) fn shot<A, I, R>(
    mut host: fulgurite_shell::Host<A, R, I>,
    w: u32,
    h: u32,
    page: fulgurite::Color,
    font: Option<std::sync::Arc<dyn fulgurite_shell::fonts::Fonts>>,
    renderer: Option<&mut fulgurite_shell::backend::RasterFactory>,
    path: &str,
) where
    A: fulgurite::event::App,
    I: fulgurite::invalidate::Invalidation,
    R: fulgurite::retain::Retention,
{
    use fulgurite_shell::software::Canvas;
    // **The window's fonts object, not the fontdue stack** (M92/T92.26):
    // the caller resolves it as the window does (`fonts::fonts_for`, the
    // program's lender or the shell's stack), so a window built without
    // `fonts` shoots its own face, and this names no font library.
    let mut canvas = match font.as_deref() {
        Some(f) => Canvas::with_font(w, h, f),
        None => Canvas::new(w, h),
    };
    let mut metrics = font.as_deref().map(|f| f.measurer(1.0));
    for _ in 0..2 {
        match metrics.as_mut() {
            Some(m) => {
                host.pump_with(&mut **m);
            }
            None => {
                host.pump();
            }
        }
    }
    // The page the booted state names, when the program keyed one
    // (`Program::page_by`, M92/T92.94), as the window's present asks.
    let page_now = host.page().unwrap_or(page);
    // **The program's own renderer, when it names one** (M92/T92.46's
    // `Program::renderer_with`; R-g-close-40, fixed by M92/T92.56): the
    // shot is the window's frame, and the window draws with that
    // renderer. It drew with the shell's canvas whatever the program
    // named. The factory is handed a target with no window behind it
    // ([`NoWindow`]): a renderer that draws into memory has no use for
    // one, and one that needs a window answers `None` and the canvas
    // draws.
    let made = renderer.and_then(|f| {
        let target = fulgurite_shell::backend::BackendTarget {
            window: std::sync::Arc::new(NoWindow),
            width: w,
            height: h,
            font: font.clone(),
            accept_cpu: false,
            gpu: fulgurite_shell::program::GpuOptions::DEFAULT,
            diagnostic: fulgurite_shell::program::stderr_diagnostic,
        };
        f(&target)
    });
    let bytes = match made {
        Some(mut raster) => {
            raster.resize(w, h);
            let mut paint = font.as_deref().map(|f| f.painter());
            raster.render_scene(fulgurite::Scene {
                page: Some(page_now),
                images: fulgurite_shell::session::FrameSource::images(&host),
                text: fulgurite::display::lend_text(paint.as_deref_mut()),
                ..fulgurite::Scene::whole(&host.list, w, h)
            });
            let (rw, rh, px) = raster.rgba();
            let mut out = format!("P6\n{rw} {rh}\n255\n").into_bytes();
            for p in px.chunks_exact(4) {
                out.extend_from_slice(&p[..3]);
            }
            out
        }
        None => {
            canvas.clear(page_now);
            host.render(&mut canvas);
            canvas.to_ppm()
        }
    };
    std::fs::write(path, bytes).expect("FULGURITE_SHOT: write frame");
    // `FULGURITE_PROFILE=1` beside it: what each stage of that frame costs
    // (M60/T60.4; `fulgurite_shell::profile`). `FULGURITE_PROFILE_CLICK`
    // names the node whose click the partial path measures.
    if std::env::var_os("FULGURITE_PROFILE").is_some() {
        let click = std::env::var("FULGURITE_PROFILE_CLICK").ok();
        let mut block = fulgurite::cx::BlockMetrics;
        let m: &mut dyn fulgurite::TextMeasure = match metrics.as_mut() {
            Some(m) => &mut **m,
            None => &mut block,
        };
        fulgurite_shell::profile::profile(&mut host, &mut canvas, m, page, click.as_deref());
    }
}

/// **A target with no window behind it**, for a shot's renderer — both
/// handles answer `Unavailable` (M92/T92.56, R-g-close-40).
#[cfg(feature = "test-hooks")]
struct NoWindow;

#[cfg(feature = "test-hooks")]
impl winit::raw_window_handle::HasWindowHandle for NoWindow {
    fn window_handle(&self) -> Result<winit::raw_window_handle::WindowHandle<'_>, winit::raw_window_handle::HandleError> {
        Err(winit::raw_window_handle::HandleError::Unavailable)
    }
}

#[cfg(feature = "test-hooks")]
impl winit::raw_window_handle::HasDisplayHandle for NoWindow {
    fn display_handle(&self) -> Result<winit::raw_window_handle::DisplayHandle<'_>, winit::raw_window_handle::HandleError> {
        Err(winit::raw_window_handle::HandleError::Unavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M91/T91.59: `FULGURITE_SCALE` takes a finite scale above zero and
    /// refuses everything else, which leaves the monitor's scale in force.
    #[test]
    fn a_forced_scale_parses_only_a_positive_finite_number() {
        let cases = [
            (Some("2"), Some(2.0)),
            (Some(" 1.5 "), Some(1.5)),
            (None, None),
            (Some(""), None),
            (Some("0"), None),
            (Some("-2"), None),
            (Some("inf"), None),
            (Some("NaN"), None),
            (Some("two"), None),
        ];
        for (v, want) in cases {
            println!("FULGURITE_SCALE={v:?} -> {:?} (want {want:?})", parse_scale(v));
            assert_eq!(parse_scale(v), want, "FULGURITE_SCALE={v:?}");
        }
    }

    /// M92/T92.25: each of the seven is found when it alone is set, and an
    /// environment with none of them (and the end user's
    /// `FULGURITE_BACKEND`) names nothing. The end-to-end half, a release
    /// window that exits non-zero naming the variable, is
    /// `scripts/release_window_shape.sh`'s.
    #[test]
    fn each_test_hook_is_named_when_it_alone_is_set() {
        for name in VARS {
            let got = first_set(|n| n == name);
            println!("only {name} set -> {got:?}");
            assert_eq!(got, Some(name), "{name} set alone is not the hook named");
        }
        let got = first_set(|n| n == "FULGURITE_BACKEND" || n == "FULGURITE_FONT");
        println!("FULGURITE_BACKEND and FULGURITE_FONT set -> {got:?} (want None)");
        assert_eq!(got, None, "a variable every build reads was named as a test hook");
    }
}
