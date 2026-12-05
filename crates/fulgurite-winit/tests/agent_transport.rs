//! **The turnkey window's agent endpoint, through a real event loop** —
//! M39/T39.0 (`docs/plan-agent-transport.md`).
//!
//! The assembly check: `fulgurite_winit::agent::serve`, with every
//! request crossing to a winit event loop through its proxy exactly as
//! `run` wires it, answered by a handler that counts what it executed.
//! The display-free half — the transport alone, byte for byte, with a
//! counting allocator — is `crates/fulgurite-agent/tests/transport.rs`;
//! this binary is the proof that the window really serves through it.
//!
//! `harness = false`, because winit wants the main thread and a display.
//! **Without a display it prints a line and exits 0** — a plain
//! `cargo test` may skip — unless `FULGURITE_REQUIRE_DISPLAY=1`, where a
//! missing display is a failure (M43 §2.2's skip policy). `dev-shape` and
//! `test-fast` set it, through `scripts/requirement.sh`, unless
//! `FULGURITE_ALLOW_SKIP=1` (M94/T94.13, R-h-gates-1): until then nothing
//! did, and the skip was the recipes' pass.
//!
//! # Cases
//!
//! Each prints its quantity beside its bound. A case can carry
//! `red_until`: it is then *expected* red until that task lands, prints
//! `XFAIL`, and **fails the run if it goes green** — so a fix that lands
//! without removing its marker is noticed, and a marker cannot hide a
//! regression of anything already green.
//!
//! Ports 7812 and 7813 (the milestone's range is 7810–7819), and 7862
//! and 7863 for M48/T48.4's and T48.12's windows (M48's range is
//! 7860–7869), and 7864 for M92/T92.95's opted-in window. T48.12's
//! children end themselves with `FULGURITE_FRAME_REPORT=3`, which prints
//! how many frames were journaled.
//!
//! **The clipboard case writes the display's clipboard** (M92/T92.95): a
//! sentinel, held for the case and dropped after it. Under CI that is the
//! Xephyr's; on a desktop it is yours.
//!
//! # A real window's journal (M48/T48.4, R13-F8)
//!
//! The handler above only counts methods. The last case runs a
//! **`Session`-backed window** — `fulgurite_winit::run`, in a child
//! process, because `run` owns its event loop until the window closes —
//! and asserts that after `input.click`, `ui.lastChange` with
//! `since = reply.frame - 1` is non-empty. That holds only if the redraw
//! `answer_agent` requests ran and fed the journal; deleting it (the
//! review's `1beed32`) left every live drive green.
//!
//! **That case waited 300 ms between the two** (it reads at once since
//! 2026-11-21), and so never saw what a
//! client that does not wait meets (R-g-close-57): winit serves every
//! queued request before any redraw, so a read queued behind the click
//! was answered from the frame before it. A second case, on the same
//! window, pipelines the read behind the click with every core kept
//! busy, and counts the reads that came back empty.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite_winit::agent::{self, Rpc};
use fulgurite_winit::UserEvent;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;

const MAIN: &str = "127.0.0.1:7812";
const WILD_PORT: u16 = 7813;
/// M48/T48.4: the session-backed window's endpoint.
const SESSION: &str = "127.0.0.1:7862";

// ---- M48/T48.4: an application for a real window ----------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct SUi {
    #[widget_id("count")]
    count: Label<String>,
    #[widget_id("inc")]
    inc: Button<STally>,
}

#[derive(DeriveApp, Default)]
struct STally {
    #[tree]
    ui: SUi,
    #[bind(ui.count, "count {}")]
    n: i64,
}

/// M48/T48.12: an application that animates forever, so a window draws
/// frames with no input at all.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct AUi {
    l: Label<String>,
}

#[derive(Default)]
struct Spin {
    ui: AUi,
    t: f32,
}

impl fulgurite::event::App for Spin {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self {
        self
    }
    type Tree = AUi;
    type Msg = fulgurite::event::Never;
    fn apply(_: &mut Self, m: Self::Msg) -> bool {
        match m {}
    }
    fn tree(&self) -> &AUi {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut AUi {
        &mut self.ui
    }
    fn tick(&mut self, dt_ms: f32) -> bool {
        self.t += dt_ms;
        true
    }
}

/// M92/T92.95's second review (the frame-path read): an application that
/// reads the clipboard **a frame after** the press that asked for it. A
/// press on `#paste` sets `pending`; the next `tick` pushes a
/// `ClipboardRead`, so the request is left by a frame the WINDOW pumps,
/// not by the agent's call, and is drained on the frame path. The answer
/// lands in `#value`, which `ui.getTree` reports.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct PUi {
    #[widget_id("value")]
    value: Label<String>,
    #[widget_id("paste")]
    paste: Button<Paster>,
}

#[derive(Default)]
struct Paster {
    ui: PUi,
    requests: fulgurite::request::Requests<4>,
    pending: bool,
    asked: bool,
}

impl fulgurite::event::App for Paster {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self {
        self
    }
    type Tree = PUi;
    type Msg = String;
    fn apply(this: &mut Self, m: String) -> bool {
        this.ui.value.set(m);
        true
    }
    fn tree(&self) -> &PUi {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut PUi {
        &mut self.ui
    }
    fn requests(&mut self) -> Option<&mut fulgurite::request::AnyRequests> {
        Some(&mut self.requests)
    }
    fn answered(_tag: u64, a: fulgurite::request::Answer<'_>) -> Option<String> {
        Some(match a {
            fulgurite::request::Answer::Text(t) => format!("pasted {t}"),
            other => format!("{other:?}"),
        })
    }
    fn tick(&mut self, _dt_ms: f32) -> bool {
        if self.pending && !self.asked {
            use fulgurite::request::{ClipFormat, ClipKind, Request};
            self.asked = self.requests.push(Request::ClipboardRead { tag: 9, kind: ClipKind::Clipboard, format: ClipFormat::Text });
        }
        // Animating while a press waits for its read, so the window pumps
        // the frame that asks.
        self.pending && !self.asked
    }
}

/// Run the spinning window as a child with `FULGURITE_FRAME_REPORT=3` and
/// read back its "N frames drawn, M journaled" line, and its stderr.
///
/// `which`: `"none"`, a program that names no address; `"named"`, one that
/// names an address, run without `FULGURITE_AGENT_ADDR`; `"endpoint"`,
/// the same program run with `FULGURITE_AGENT_ADDR=default` (M92/T92.95).
fn frame_report(which: &str) -> (Option<u64>, String, String) {
    let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
    cmd.env("FULGURITE_SPIN_CHILD", which)
        .env("FULGURITE_FRAME_REPORT", "3")
        .env_remove("FULGURITE_AGENT_ADDR")
        .env_remove("FULGURITE_AGENT");
    if which == "endpoint" {
        cmd.env("FULGURITE_AGENT_ADDR", "default");
    }
    let out = cmd.output().expect("spawn the spin child");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let line = err.lines().find(|l| l.contains("frames drawn")).unwrap_or("").to_string();
    let journaled = line
        .split(", ")
        .nth(1)
        .and_then(|s| s.split_whitespace().next())
        .and_then(|n| n.parse().ok());
    (journaled, line, err)
}

/// M48/T48.4's session window as a child, with `env` set and
/// `FULGURITE_AGENT_ADDR` / `FULGURITE_AGENT_CLIPBOARD` cleared before it;
/// and whether `addr` answered within 60 s (a hang ceiling: a window
/// starts in a second, and a loaded machine can take several;
/// docs/results-load-independence.md).
///
/// **A child that never answers says why** (M97, R-k-close-16): the wait
/// ends as soon as the child has exited, and the child's exit status and
/// the end of its stderr (kept in a file under `CARGO_TARGET_TMPDIR`, not
/// discarded) are printed to this test's stderr, which nextest shows with
/// the failure. `just ci bc89a2ae` failed one case on "window up false"
/// after the full 60 s and left nothing to tell a crash from a refused
/// bind from a server that never connected.
fn session_child(env: &[(&str, &str)], addr: &str) -> (std::process::Child, bool) {
    let err_path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("session-child-{}.stderr", addr.replace([':', '.'], "-")));
    let err = std::fs::File::create(&err_path).expect("create the session child's stderr file");
    let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
    cmd.env("FULGURITE_SESSION_CHILD", "1")
        .env_remove("FULGURITE_AGENT_ADDR")
        .env_remove("FULGURITE_AGENT")
        .env_remove("FULGURITE_AGENT_CLIPBOARD")
        .stdout(std::process::Stdio::null())
        .stderr(err);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let mut child = cmd.spawn().expect("spawn the session child");
    let deadline = Instant::now() + HANG;
    let mut up = false;
    let mut exited = None;
    while Instant::now() < deadline && !up {
        up = rpc(addr, "ui.getTree", "{}").is_some();
        if !up {
            exited = child.try_wait().ok().flatten();
            if exited.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    if !up {
        let text = std::fs::read_to_string(&err_path).unwrap_or_default();
        let tail: Vec<&str> = text.lines().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect();
        eprintln!(
            "session child for {addr} never answered: {}; its stderr ends:\n{}",
            match exited {
                Some(st) => format!("it exited, {st}"),
                None => format!("still running after {} s", HANG.as_secs()),
            },
            tail.join("\n")
        );
    }
    (child, up)
}

/// How long a read or a wait may take before it is a hang. Every wait in
/// this file is for something that happens at once on an idle machine;
/// the ceiling decides only a run that would otherwise wait for ever.
const HANG: Duration = Duration::from_secs(60);

/// The paste child's label before its read is answered.
const UNPASTED: &str = "nothing pasted";

/// One JSON-RPC call on its own connection, or `None` on any failure.
fn rpc(addr: &str, method: &str, params: &str) -> Option<serde_json::Value> {
    let mut s = TcpStream::connect(addr).ok()?;
    s.write_all(format!("{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"{method}\",\"params\":{params}}}\n").as_bytes())
        .ok()?;
    s.set_read_timeout(Some(HANG)).ok()?;
    let mut line = Vec::new();
    let mut b = [0u8; 1];
    loop {
        match s.read(&mut b) {
            Ok(1) if b[0] == b'\n' => break,
            Ok(1) => line.push(b[0]),
            _ => return None,
        }
    }
    serde_json::from_slice(&line).ok()
}

/// How many click-then-read pairs [`stale_reads`] pipelines.
const PIPELINED: usize = 40;

/// R-g-close-57: `PIPELINED` times, on one connection, a `ui.lastChange`
/// for the mark and then an `input.click` on `#inc` and a
/// `ui.lastChange` since the mark **written together**, so the read is
/// queued before the click's reply leaves. Every core is kept busy
/// meanwhile, by threads that stop when this returns. Answers how many
/// clicks were handled and how many of the reads after them reported no
/// change -- a journal behind the click it was asked about.
fn stale_reads(n: usize) -> Option<(usize, usize)> {
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let cores = std::thread::available_parallelism().map_or(4, |c| c.get());
    let spinners: Vec<_> = (0..cores + cores / 4)
        .map(|_| {
            let stop = stop.clone();
            std::thread::spawn(move || {
                let mut x = 0u64;
                while !stop.load(Ordering::Relaxed) {
                    x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
                }
            })
        })
        .collect();
    let run = || -> Option<(usize, usize)> {
        let mut s = TcpStream::connect(SESSION).ok()?;
        s.set_read_timeout(Some(HANG)).ok()?;
        let mut r = std::io::BufReader::new(s.try_clone().ok()?);
        let mut line = String::new();
        let mut next = |r: &mut std::io::BufReader<TcpStream>| -> Option<serde_json::Value> {
            line.clear();
            std::io::BufRead::read_line(r, &mut line).ok()?;
            serde_json::from_str(&line).ok()
        };
        let (mut landed, mut stale) = (0, 0);
        for k in 0..n {
            s.write_all(format!("{{\"jsonrpc\":\"2.0\",\"id\":{k},\"method\":\"ui.lastChange\",\"params\":{{}}}}\n").as_bytes()).ok()?;
            let mark = next(&mut r)?["result"]["frame"].as_u64()?;
            s.write_all(
                format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"input.click\",\"params\":{{\"selector\":\"#inc\"}}}}\n\
                     {{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ui.lastChange\",\"params\":{{\"since\":{mark}}}}}\n"
                )
                .as_bytes(),
            )
            .ok()?;
            landed += usize::from(next(&mut r)?["result"]["handled"] == true);
            stale += usize::from(next(&mut r)?["result"]["changed"].as_array().is_none_or(|a| a.is_empty()));
        }
        Some((landed, stale))
    };
    let out = run();
    stop.store(true, Ordering::Relaxed);
    for t in spinners {
        let _ = t.join();
    }
    out
}

// ---- a counting allocator: live bytes, and the peak since a reset -----------

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        let p = unsafe { std::alloc::System.alloc(l) };
        if !p.is_null() {
            let now = LIVE.fetch_add(l.size(), Ordering::Relaxed) + l.size();
            PEAK.fetch_max(now, Ordering::Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        unsafe { std::alloc::System.dealloc(p, l) };
        LIVE.fetch_sub(l.size(), Ordering::Relaxed);
    }
    unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, new: usize) -> *mut u8 {
        let q = unsafe { std::alloc::System.realloc(p, l, new) };
        if !q.is_null() {
            if new >= l.size() {
                let now = LIVE.fetch_add(new - l.size(), Ordering::Relaxed) + (new - l.size());
                PEAK.fetch_max(now, Ordering::Relaxed);
            } else {
                LIVE.fetch_sub(l.size() - new, Ordering::Relaxed);
            }
        }
        q
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

// ---- the loop: count, answer, and exit on request ---------------------------

struct Loop {
    executed: Arc<AtomicUsize>,
}

impl ApplicationHandler<UserEvent> for Loop {
    fn resumed(&mut self, _: &ActiveEventLoop) {}
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
    #[allow(unreachable_patterns)] // `hot` adds variants under workspace unification
    fn user_event(&mut self, el: &ActiveEventLoop, ev: UserEvent) {
        if let UserEvent::Agent(Rpc { req, reply }) = ev {
            let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
            if method == "test.exit" {
                el.exit();
            } else {
                self.executed.fetch_add(1, Ordering::SeqCst);
            }
            let _ = reply.send(serde_json::json!({
                "jsonrpc": "2.0", "id": req.get("id").cloned().unwrap_or(serde_json::Value::Null),
                "result": { "executed": method }
            }));
        }
    }
}

// ---- the cases -------------------------------------------------------------

struct Outcome {
    name: String,
    green: bool,
    line: String,
    red_until: Option<&'static str>,
}

fn fixtures() -> Vec<(String, Vec<u8>)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../fulgurite-agent/tests/browser");
    let mut v: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "bin"))
        .map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), std::fs::read(&p).unwrap()))
        .collect();
    v.sort();
    v
}

/// Write `bytes` and read to EOF or `timeout`. Returns the replies
/// (lines) and whether **the server** closed. The write side stays open,
/// as a browser's does while it waits for a response: a half-close here
/// would hand the server an EOF and make every loop look like it closed.
fn play(addr: &str, bytes: &[u8], timeout: Duration) -> (usize, bool) {
    let Ok(mut s) = TcpStream::connect(addr) else { return (0, true) };
    let _ = s.write_all(bytes);
    s.set_read_timeout(Some(timeout)).unwrap();
    let mut got = Vec::new();
    let mut buf = [0u8; 4096];
    let closed = loop {
        match s.read(&mut buf) {
            Ok(0) => break true,
            Ok(n) => got.extend_from_slice(&buf[..n]),
            Err(_) => break false,
        }
    };
    (got.iter().filter(|&&b| b == b'\n').count(), closed)
}

fn line_client(addr: &str, id: u64) -> Option<(TcpStream, Duration)> {
    let mut s = TcpStream::connect(addr).ok()?;
    let t = Instant::now();
    s.write_all(format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"ui.getTree\"}}\n").as_bytes()).ok()?;
    s.set_read_timeout(Some(HANG)).unwrap();
    let mut b = [0u8; 1];
    let mut line = Vec::new();
    loop {
        match s.read(&mut b) {
            Ok(1) if b[0] == b'\n' => return Some((s, t.elapsed())),
            Ok(1) => line.push(b[0]),
            _ => return None,
        }
    }
}

fn line_exit() -> Option<()> {
    let mut s = TcpStream::connect(MAIN).ok()?;
    s.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"test.exit\"}\n").ok()?;
    s.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    let _ = s.read(&mut [0u8; 256]);
    Some(())
}

fn drive(executed: Arc<AtomicUsize>) -> Vec<Outcome> {
    let mut out = Vec::new();
    let ex = || executed.load(Ordering::SeqCst);

    // Accept direction first: a line client is answered at all.
    let before = ex();
    let answered = line_client(MAIN, 1).is_some();
    out.push(Outcome {
        name: "a line client is answered".into(),
        green: answered && ex() == before + 1,
        line: format!("answered {answered}; executed {} / expected 1", ex() - before),
        red_until: None,
    });

    // Every browser vector, each on its own connection.
    for (name, bytes) in fixtures() {
        let before = ex();
        let t = Instant::now();
        let (replies, closed) = play(MAIN, &bytes, HANG);
        let n = ex() - before;
        out.push(Outcome {
            name: format!("browser vector {name}"),
            green: n == 0 && closed,
            line: format!(
                "methods executed {n} / bound 0; replies before close {replies}; closed {closed} after {} ms",
                t.elapsed().as_millis()
            ),
            // Green since T39.1: the request line ends the connection.
            red_until: None,
        });
    }

    // R14-F2: a wildcard address is bound and answered.
    //
    // **In a child** since M42/T42.1: a refused bind now ends the process
    // with status 3 (`docs/plan-drive-identity.md` §2.2), so serving
    // `0.0.0.0` in this process would end the test. The child is this
    // binary with `FULGURITE_WILD_CHILD` set, serving through `agent::serve`
    // on its own event loop's proxy.
    {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .env("FULGURITE_WILD_CHILD", "1")
            .env_remove("FULGURITE_AGENT_ALLOW_REMOTE")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawn the wildcard child");
        let deadline = Instant::now() + HANG;
        let mut answered = false;
        let mut status = None;
        while Instant::now() < deadline && !answered && status.is_none() {
            answered = line_client(&format!("127.0.0.1:{WILD_PORT}"), 2).is_some();
            status = child.try_wait().ok().flatten();
            if !answered {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        // Reaped on every path; a kill after the child exited is a no-op.
        let _ = child.kill();
        let _ = child.wait();
        let code = status.and_then(|s| s.code());
        out.push(Outcome {
            name: "a 0.0.0.0 bind is refused, and the window exits 3".into(),
            green: !answered && code == Some(3),
            line: format!(
                "0.0.0.0:{WILD_PORT} bound and answered: {answered} / expected false; \
                 child exit {code:?} / expected Some(3)"
            ),
            red_until: None,
        });
    }

    // R14-F3: an idle client locks every other client out.
    {
        let idle = TcpStream::connect(MAIN).expect("idle client connects");
        std::thread::sleep(Duration::from_millis(100));
        let second = line_client(MAIN, 3);
        let ms = second.as_ref().map(|(_, d)| d.as_millis());
        drop(idle);
        drop(second);
        out.push(Outcome {
            name: "an idle client does not block a second".into(),
            green: ms.is_some(),
            line: format!("second client answered in {ms:?} ms (a hang ceiling of {} s)", HANG.as_secs()),
            red_until: None,
        });
    }

    // R14-F3: a line with no newline grows the process by what was sent.
    {
        const FLOOD: usize = 32 << 20;
        let base = LIVE.load(Ordering::SeqCst);
        PEAK.store(base, Ordering::SeqCst);
        let mut s = TcpStream::connect(MAIN).expect("flood connects");
        s.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
        let chunk = vec![b'x'; 1 << 16];
        let mut sent = 0;
        while sent < FLOOD {
            match s.write(&chunk) {
                Ok(n) => sent += n,
                Err(_) => break,
            }
        }
        std::thread::sleep(Duration::from_millis(300));
        let grew = PEAK.load(Ordering::SeqCst).saturating_sub(base);
        drop(s);
        std::thread::sleep(Duration::from_millis(200));
        out.push(Outcome {
            name: "a line without a newline is capped".into(),
            green: grew < 2 << 20,
            line: format!("sent {} KiB; grew {} KiB / bound 2048 KiB", sent >> 10, grew >> 10),
            red_until: None,
        });
    }

    // M48/T48.4 (R13-F8): a real window's redraw feeds the journal.
    {
        // The program names SESSION; since M92/T92.95 only a run that sets
        // FULGURITE_AGENT_ADDR serves it.
        let (mut child, up) = session_child(&[("FULGURITE_AGENT_ADDR", "default")], SESSION);
        let (mut landed, mut changes, mut frame) = (false, 0usize, 0u64);
        if up {
            // The window's first frame seeds the journal: waited for (a
            // frame number above 0), where a 200 ms sleep guessed at it.
            let t = Instant::now();
            while t.elapsed() < HANG
                && rpc(SESSION, "ui.lastChange", "{}").and_then(|r| r["result"]["frame"].as_u64()).unwrap_or(0) == 0
            {
                std::thread::sleep(Duration::from_millis(20));
            }
            if let Some(r) = rpc(SESSION, "input.click", r##"{"selector":"#inc"}"##) {
                landed = r["result"]["handled"] == true;
                frame = r["result"]["frame"].as_u64().unwrap_or(0);
            }
            // The redraw the click asked for, read with **no wait**: since
            // R-g-close-57 a journal read draws the frame an earlier
            // request is owed before it answers, so one read straight
            // after the click is exact on any machine. It was one 300 ms
            // sleep, which load decides; a poll would not do either,
            // because a later frame from anywhere would satisfy it (an
            // injection deleting the redraw stayed green under a 60 s poll:
            // docs/results-load-independence.md).
            if let Some(lc) = rpc(SESSION, "ui.lastChange", &format!(r#"{{"since":{}}}"#, frame.saturating_sub(1))) {
                changes = lc["result"]["changed"].as_array().map_or(0, |a| a.len());
            }
        }
        // **R-g-close-57: and with no wait at all.** A 300 ms wait was
        // the only thing this case had ever exercised, and it is the
        // one ordering a real client does not promise: winit serves every
        // queued request before any redraw, so a client whose next
        // request is queued first reads the journal from the frame
        // *before* its click. `just widget-drive` met it on a loaded
        // machine as "the input did not reach the widget" for clicks that
        // had landed. Here the read is pipelined behind the click on one
        // connection, with every core kept busy for the case, which is
        // what made the drive lose the race about half the time.
        let pipelined = if up { stale_reads(PIPELINED) } else { None };
        let _ = child.kill();
        let _ = child.wait();
        let (landed_n, stale) = pipelined.unwrap_or((0, PIPELINED));
        out.push(Outcome {
            name: "a journal read pipelined behind a click sees the click".into(),
            green: up && landed_n == PIPELINED && stale == 0,
            line: format!(
                "{landed_n} of {PIPELINED} clicks landed; {stale} of {PIPELINED} pipelined \
                 `ui.lastChange` reads answered from the frame before the click (bound 0)"
            ),
            red_until: None,
        });
        out.push(Outcome {
            name: "a session window's redraw feeds the journal".into(),
            green: up && landed && changes >= 1,
            line: format!(
                "window up {up}, click landed {landed}; lastChange after click: {changes} changes \
                 (must be >= 1), since {}",
                frame.saturating_sub(1)
            ),
            red_until: None,
        });
    }

    // M48/T48.12 (R14-F8): no endpoint, no journal -- and with one,
    // every frame journaled (the accept direction).
    {
        let (none, line_none, _) = frame_report("none");
        out.push(Outcome {
            name: "a window with no endpoint journals nothing".into(),
            green: none == Some(0),
            line: format!("journaled {none:?} / bound Some(0) -- \"{line_none}\""),
            red_until: None,
        });
        let (some, line_some, err_some) = frame_report("endpoint");
        let listening = err_some.contains("agent: listening on");
        out.push(Outcome {
            name: "a window with an endpoint journals every frame".into(),
            green: some == Some(3) && listening,
            line: format!("journaled {some:?} / expected Some(3), served {listening} -- \"{line_some}\""),
            red_until: None,
        });
        // M92/T92.95 (R-g-robust-2): a program that names an address,
        // run without FULGURITE_AGENT_ADDR, as a shipped binary is: no
        // listener, and one line on stderr says how to serve it.
        let (named, line_named, err_named) = frame_report("named");
        let served = err_named.contains("agent: listening on");
        let note = err_named.lines().find(|l| l.contains("agent: not served")).unwrap_or("").to_string();
        out.push(Outcome {
            name: "a program's address is not served by a run that does not ask".into(),
            green: named == Some(0) && !served && !note.is_empty(),
            line: format!(
                "journaled {named:?} / bound Some(0); served {served} / expected false; \
                 note {note:?} -- \"{line_named}\""
            ),
            red_until: None,
        });
    }

    // M92/T92.95 (R-g-robust-1): `app.copy` with nothing selected does not
    // hand out the desktop's clipboard. This process puts a sentinel on it
    // (an X11 owner must stay alive, so the handle is held to the end of
    // the case) and asks the session window, which has no selection.
    {
        const SENTINEL: &str = "fulgurite-T92.95-sentinel-7f3a";
        let mut board = fulgurite_winit::Clipboard::new();
        let put = board.is_open() && board.set(SENTINEL) && board.get().as_deref() == Some(SENTINEL);
        let (mut child, up) = session_child(&[("FULGURITE_AGENT_ADDR", SESSION)], SESSION);
        let reply = if up { rpc(SESSION, "app.copy", "{}") } else { None };
        let _ = child.kill();
        let _ = child.wait();
        let text = reply.as_ref().map(|r| r.to_string()).unwrap_or_default();
        let r = reply.as_ref().map(|r| &r["result"]);
        let leaked = text.contains(SENTINEL);
        let copied_null = r.is_some_and(|r| r["copied"].is_null() && r["matches"].is_null());
        out.push(Outcome {
            name: "app.copy with nothing selected does not return the clipboard".into(),
            green: put && up && reply.is_some() && copied_null && !leaked,
            line: format!(
                "sentinel on the clipboard {put}, window up {up}; reply {text}; \
                 sentinel in the reply {leaked} / expected false"
            ),
            red_until: None,
        });
        // The accept direction: a run that opts in reads the clipboard
        // back, on another port so the first child's cannot answer.
        const OPTED: &str = "127.0.0.1:7864";
        let (mut child, up) =
            session_child(&[("FULGURITE_AGENT_ADDR", OPTED), ("FULGURITE_AGENT_CLIPBOARD", "1")], OPTED);
        let reply = if up { rpc(OPTED, "app.copy", "{}") } else { None };
        let _ = child.kill();
        let _ = child.wait();
        let got = reply.as_ref().and_then(|r| r["result"]["clipboard"].as_str().map(str::to_string));
        out.push(Outcome {
            name: "with FULGURITE_AGENT_CLIPBOARD=1, app.copy returns the clipboard".into(),
            green: put && up && got.as_deref() == Some(SENTINEL),
            line: format!("window up {up}; clipboard {got:?} / expected {SENTINEL:?}"),
            red_until: None,
        });
        // The frame-path read (M92/T92.95's security review): the agent
        // presses a button whose application reads the clipboard on the
        // NEXT frame. Without the opt-in the text must not reach the
        // agent by any path, here `ui.getTree` on the label the answer
        // lands in. The press is asserted to land, and the read to have
        // been answered (the label changes), so a refusal is seen as one.
        const PASTE: &str = "127.0.0.1:7865";
        let (mut child, up) =
            session_child(&[("FULGURITE_PASTE_CHILD", "1"), ("FULGURITE_AGENT_ADDR", PASTE)], PASTE);
        let mut landed = false;
        let mut tree = String::new();
        if up {
            landed = rpc(PASTE, "input.click", r##"{"selector":"#paste"}"##)
                .is_some_and(|r| r["result"]["handled"] == true);
            // Answered is the label leaving its first text. It was "contains
            // `pasted`", which "nothing pasted" already does, so the wait
            // ended on the first read and, when the read was slower than
            // that (under load), "answered" held for a read that had not
            // been (docs/results-load-independence.md).
            let deadline = Instant::now() + HANG;
            while Instant::now() < deadline {
                tree = rpc(PASTE, "ui.getTree", "{}").map(|r| r.to_string()).unwrap_or_default();
                if !tree.is_empty() && !tree.contains(UNPASTED) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        let answered = !tree.is_empty() && !tree.contains(UNPASTED) && (tree.contains("pasted") || tree.contains("Refused"));
        let leaked = tree.contains(SENTINEL);
        let shown = ["pasted", "Refused(Unsupported)", "Refused"]
            .iter()
            .find(|w| tree.contains(**w))
            .copied()
            .unwrap_or("nothing");
        out.push(Outcome {
            name: "a clipboard read an agent's press causes on a later frame does not reach the agent".into(),
            green: put && up && landed && answered && !leaked,
            line: format!(
                "window up {up}, press landed {landed}, read answered {answered} (the label shows {shown:?}); \
                 sentinel in ui.getTree {leaked} / expected false"
            ),
            red_until: None,
        });
        // The accept direction: the same press in a run that opted in is
        // answered from the clipboard, so the refusal above is the gate's
        // and not a read that never worked.
        let (mut child, up) = session_child(
            &[("FULGURITE_PASTE_CHILD", "1"), ("FULGURITE_AGENT_ADDR", PASTE), ("FULGURITE_AGENT_CLIPBOARD", "1")],
            PASTE,
        );
        let mut tree = String::new();
        if up && rpc(PASTE, "input.click", r##"{"selector":"#paste"}"##).is_some() {
            let deadline = Instant::now() + HANG;
            while Instant::now() < deadline && (tree.is_empty() || tree.contains(UNPASTED)) {
                tree = rpc(PASTE, "ui.getTree", "{}").map(|r| r.to_string()).unwrap_or_default();
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        let read = tree.contains(&format!("pasted {SENTINEL}"));
        let label: String = tree.find("pasted").map_or("none", |at| &tree[at..]).chars().take(60).collect();
        out.push(Outcome {
            name: "with FULGURITE_AGENT_CLIPBOARD=1, that read is answered".into(),
            green: put && up && read,
            line: format!("window up {up}; the label reads \"pasted {SENTINEL}\": {read} / expected true (it reads {label:?})"),
            red_until: None,
        });
        drop(board);
    }

    // Stop the loop through the endpoint itself.
    let _ = line_exit();
    out
}

fn main() {
    // `harness = false` means libtest's flags arrive here. `--list` is
    // how scripts/check_test_counts.sh (M43/T43.9) counts a binary's tests,
    // so answer it in libtest's terse format and stop: the cases are one
    // test with many vectors, and listing must never open a window.
    //
    // **`--list --ignored` answers nothing** (M94, R-h-close-28): the test
    // is not ignored. cargo-nextest asks both questions, and a binary that
    // answered `--ignored` with its test as well was counted ignored and
    // never run -- in `dev-shape` and `test-fast` alike, from the day they
    // moved to nextest (commit f8fcd626) -- while `check_test_counts.sh` still
    // read one test listed.
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--list") {
        if !args.iter().any(|a| a == "--ignored") {
            println!("agent_transport: test");
        }
        return;
    }
    if let Ok(which) = std::env::var("FULGURITE_SPIN_CHILD") {
        // M48/T48.12's child: a spinning window, with or without an
        // endpoint; `FULGURITE_FRAME_REPORT` ends it after three frames.
        let agent = (which != "none").then(|| "127.0.0.1:7863".to_string());
        fulgurite_winit::run(
            Spin::default(),
            fulgurite_winit::Config { agent, width: 120, height: 80, ..Default::default() },
        )
        .expect("the window's backend");
        return;
    }
    if std::env::var("FULGURITE_PASTE_CHILD").is_ok() {
        let mut app = Paster::default();
        app.ui.value.set(UNPASTED.to_string());
        app.ui.paste.label = "Paste";
        app.ui.paste.on_click = Some(|p: &mut Paster, _: &fulgurite::EventCtx| p.pending = true);
        fulgurite_winit::run(
            app,
            fulgurite_winit::Config { agent: Some("127.0.0.1:7865".into()), width: 240, height: 160, ..Default::default() },
        )
        .expect("the window's backend");
        return;
    }
    if std::env::var("FULGURITE_SESSION_CHILD").is_ok() {
        // M48/T48.4's child: the turnkey window, naming its endpoint,
        // which the parent's FULGURITE_AGENT_ADDR serves or does not.
        let mut app = STally::default();
        app.ui.inc.on_click = Some(|t: &mut STally, _: &fulgurite::EventCtx| t.n += 1);
        fulgurite_winit::run(
            app,
            fulgurite_winit::Config { agent: Some(SESSION.into()), width: 240, height: 160, ..Default::default() },
        )
        .expect("the window's backend");
        return;
    }
    if std::env::var("FULGURITE_WILD_CHILD").is_ok() {
        // The wildcard case's child: serve 0.0.0.0 on this loop's proxy.
        // A refused bind exits 3 inside `serve`; one that binds serves
        // until the parent kills it.
        let event_loop = EventLoop::<UserEvent>::with_user_event().build().expect("display");
        let proxy = event_loop.create_proxy();
        std::thread::spawn(move || agent::serve(format!("0.0.0.0:{WILD_PORT}"), proxy));
        event_loop.run_app(&mut Loop { executed: Arc::new(AtomicUsize::new(0)) }).expect("run");
        return;
    }
    let require = std::env::var("FULGURITE_REQUIRE_DISPLAY").is_ok_and(|v| v == "1");
    let event_loop = match EventLoop::<UserEvent>::with_user_event().build() {
        Ok(el) => el,
        Err(e) => {
            if require {
                println!("agent_transport: no display ({e}), and FULGURITE_REQUIRE_DISPLAY=1: FAIL, a skip is not a pass");
            } else {
                println!("agent_transport: no display ({e}), skipped");
            }
            std::process::exit(if require { 1 } else { 0 });
        }
    };
    let executed = Arc::new(AtomicUsize::new(0));
    let proxy = event_loop.create_proxy();
    {
        let p = proxy.clone();
        std::thread::spawn(move || agent::serve(MAIN.to_string(), p));
    }
    // Wait for the port, then drive from a thread while the loop runs here.
    let deadline = Instant::now() + HANG;
    while TcpStream::connect(MAIN).is_err() {
        assert!(Instant::now() < deadline, "{MAIN} never came up");
        std::thread::sleep(Duration::from_millis(20));
    }
    let (tx, rx) = std::sync::mpsc::channel();
    {
        let executed = executed.clone();
        std::thread::spawn(move || {
            let _ = tx.send(drive(executed));
        });
    }
    event_loop.run_app(&mut Loop { executed }).expect("run");
    let outcomes = rx.recv_timeout(HANG).expect("the driver finished");

    let mut bad = 0;
    for o in &outcomes {
        let verdict = match (o.green, o.red_until) {
            (true, None) => "ok",
            (false, None) => {
                bad += 1;
                "FAIL"
            }
            (false, Some(_)) => "XFAIL",
            (true, Some(_)) => {
                bad += 1;
                "XPASS"
            }
        };
        let until = o.red_until.map(|t| format!(" (red until {t})")).unwrap_or_default();
        println!("{verdict:5} {}: {}{until}", o.name, o.line);
    }
    if bad > 0 {
        println!("agent_transport: {bad} unexpected; an XPASS means a fix landed: remove its `red_until`");
        std::process::exit(1);
    }
    println!("agent_transport: {} cases, all as expected", outcomes.len());
}
