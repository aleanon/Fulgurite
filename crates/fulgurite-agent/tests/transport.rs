//! **The agent transport answers only what speaks its protocol** — M39
//! (`docs/plan-agent-transport.md`), display-free.
//!
//! Every fixture in `tests/browser/` is replayed byte for byte on its own
//! connection against [`transport::serve`] and a handler that counts what
//! it executed. The captured ones are what a real browser sent — Firefox
//! 156.0 and Chrome for Testing 145.0.7632.6, recorded by
//! `scripts/capture_browser_requests.py`; the file name says which. The
//! two `hand-` ones are written by hand and say so.
//!
//! The assembly check that the turnkey window really serves through this
//! is `crates/fulgurite-winit/tests/agent_transport.rs`.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use fulgurite_agent::transport;
use serde_json::{json, Value};

// ---- a counting allocator: live bytes, and the peak since a reset --------
//
// For `a_line_without_newline_is_capped`: the transport runs in-process,
// so the test can count what a flood costs. Other tests in this binary
// run beside it and allocate kilobytes; the bound is megabytes.

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(n: usize) {
    let now = LIVE.fetch_add(n, Ordering::Relaxed) + n;
    PEAK.fetch_max(now, Ordering::Relaxed);
}

unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        let p = unsafe { std::alloc::System.alloc(l) };
        if !p.is_null() {
            grew(l.size());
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
                grew(new - l.size());
            } else {
                LIVE.fetch_sub(l.size() - new, Ordering::Relaxed);
            }
        }
        q
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// How long a read waits before it calls the server silent: a hang
/// ceiling, never reached by a server that answers.
const HANG: Duration = Duration::from_secs(30);

/// **The refusal tests take turns.** Refusal threads are capped for the
/// whole process ([`transport::MAX_REFUSALS`]), so the drip tests' refusals,
/// alive beside the seventeenth-connection test, filled the cap and its
/// refusal was dropped unanswered: 3 of 5 runs under load
/// (docs/results-load-independence.md). Each holds this, and starts once
/// no refusal from an earlier one is alive.
static REFUSALS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn refusals_alone() -> std::sync::MutexGuard<'static, ()> {
    let g = REFUSALS.lock().unwrap_or_else(|e| e.into_inner());
    let t = Instant::now();
    while transport::refusing() > 0 && t.elapsed() < HANG {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(transport::refusing(), 0, "setup: an earlier test's refusals are still alive after {HANG:?}");
    g
}

/// A server on an ephemeral loopback port whose handler counts.
fn server() -> (SocketAddr, Arc<AtomicUsize>) {
    let listener = transport::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().unwrap();
    let executed = Arc::new(AtomicUsize::new(0));
    let n = executed.clone();
    std::thread::spawn(move || {
        transport::serve(listener, move |req: Value| {
            n.fetch_add(1, Ordering::SeqCst);
            Some(json!({ "jsonrpc": "2.0", "id": req["id"], "result": { "method": req["method"] } }))
        })
    });
    (addr, executed)
}

fn fixtures() -> Vec<(String, Vec<u8>)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/browser");
    let mut v: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "bin"))
        .map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), std::fs::read(&p).unwrap()))
        .collect();
    v.sort();
    v
}

/// Write `bytes` with the write side left open — a browser's is, while
/// it waits — and read until the server closes or 30 s pass (a hang
/// ceiling: a server that closes does so at once, and it was 2 s, which
/// load can reach: docs/results-load-independence.md).
fn play(addr: SocketAddr, bytes: &[u8]) -> (Vec<Value>, bool, Duration) {
    let mut s = TcpStream::connect(addr).unwrap();
    let t = Instant::now();
    s.write_all(bytes).unwrap();
    s.set_read_timeout(Some(HANG)).unwrap();
    let mut got = Vec::new();
    let mut buf = [0u8; 4096];
    let closed = loop {
        match s.read(&mut buf) {
            Ok(0) => break true,
            Ok(n) => got.extend_from_slice(&buf[..n]),
            // A reset is the server closing with our bytes unread.
            Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => break true,
            Err(_) => break false,
        }
    };
    let replies = got
        .split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_slice(l).expect("every reply is a JSON line"))
        .collect();
    (replies, closed, t.elapsed())
}

/// **R14-F1.** Nothing a browser sends executes, and the connection
/// closes on its first line.
#[test]
fn a_browser_request_executes_nothing() {
    let (addr, executed) = server();
    let all = fixtures();
    assert!(all.len() >= 10, "the fixtures are missing: {} found", all.len());
    let mut failed = Vec::new();
    for (name, bytes) in all {
        let before = executed.load(Ordering::SeqCst);
        let (replies, closed, took) = play(addr, &bytes);
        let n = executed.load(Ordering::SeqCst) - before;
        let first = replies.first().map(|r| r["error"]["message"].to_string()).unwrap_or_default();
        println!(
            "{name}: methods executed {n} / bound 0; replies before close {}; closed {closed} after {} ms; {first}",
            replies.len(),
            took.as_millis()
        );
        if n != 0 || !closed || replies.len() > 1 {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "a browser's request was served: {failed:?}");
}

/// The accept direction: two well-formed lines on one connection are two
/// executions and two replies, ids echoed.
#[test]
fn a_line_client_is_answered() {
    let (addr, executed) = server();
    let s = TcpStream::connect(addr).unwrap();
    let mut w = s.try_clone().unwrap();
    let mut r = BufReader::new(s);
    for id in [11, 12] {
        writeln!(w, r#"{{"jsonrpc":"2.0","id":{id},"method":"ui.getTree"}}"#).unwrap();
        let mut line = String::new();
        r.read_line(&mut line).unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        println!("id {id} -> {v}");
        assert_eq!(v["id"], id, "the id is not echoed: {v}");
        assert_eq!(v["result"]["method"], "ui.getTree", "{v}");
    }
    assert_eq!(executed.load(Ordering::SeqCst), 2, "two lines, two executions");
}

/// **A reply costs a round trip, not a delayed ACK.** Twenty requests in
/// turn on one connection; **the least round trip after the first four**
/// is the figure. The stall is a floor, not noise: with the reply written
/// in pieces every request after the connection's quick-ACK start waited
/// 40.7 to 43.9 ms, so the least of sixteen is at least 40 ms however
/// idle the machine, and load only ever adds to a round trip. It was the
/// median, which load can push past 10 ms with the fix in place
/// (docs/results-load-independence.md); the median is printed beside it. A reply written in
/// pieces -- `writeln!` on the bare stream sends a `Value`'s `Display`
/// output piece by piece and the newline apart -- leaves its tail to
/// Nagle, which holds it until the client's delayed ACK: about 40 ms on
/// every request, whatever the request did. The client side writes each
/// request in one `write_all` so only the server's writes are measured.
#[test]
fn a_reply_is_not_held_for_an_ack() {
    let (addr, _) = server();
    let s = TcpStream::connect(addr).unwrap();
    let mut w = s.try_clone().unwrap();
    let mut r = BufReader::new(s);
    let mut ms = Vec::new();
    for id in 0..20 {
        let req = format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"ui.getTree\"}}\n");
        let t = Instant::now();
        w.write_all(req.as_bytes()).unwrap();
        let mut line = String::new();
        r.read_line(&mut line).unwrap();
        ms.push(t.elapsed().as_secs_f64() * 1e3);
        let v: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["id"], id, "{v}");
    }
    // The first replies are acknowledged at once (Linux's quick-ACK at a
    // connection's start), so they cannot show the stall.
    let least = ms[4..].iter().copied().fold(f64::MAX, f64::min);
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = ms[ms.len() / 2];
    println!(
        "round trip: least of requests 4..20 {least:.2} ms / bound 10 ms (a held reply's floor is 40 ms); \
         median {median:.2} ms, max {:.2} ms",
        ms[ms.len() - 1]
    );
    assert!(least < 10.0, "every reply waited at least {least:.2} ms: it is written in pieces and Nagle holds the last one");
}

/// A malformed line ends the session, and says why — including to a
/// person who pointed `curl` at the port.
#[test]
fn a_refused_line_is_named() {
    let (addr, executed) = server();
    for (bytes, code, says) in [
        (&b"GET / HTTP/1.1\r\n\r\n"[..], -32600, "not HTTP"),
        (&b"[{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ui.getTree\"}]\n"[..], -32600, "batches"),
        (&b"5\n"[..], -32600, "JSON object"),
        (&b"{not json\n"[..], -32700, "parse error"),
    ] {
        let (replies, closed, _) = play(addr, bytes);
        let r = replies.first().cloned().unwrap_or_default();
        println!("{:?} -> {r}; closed {closed}", String::from_utf8_lossy(bytes));
        assert_eq!(replies.len(), 1, "one reply, then close: {replies:?}");
        assert!(closed, "the connection stayed open");
        assert_eq!(r["error"]["code"], code, "{r}");
        assert!(r["error"]["message"].as_str().unwrap().contains(says), "{r}");
    }
    assert_eq!(executed.load(Ordering::SeqCst), 0);
}

/// **R14-F2.** A non-loopback address is refused unless overridden, and
/// every loopback spelling is accepted — both directions in one table.
#[test]
fn a_remote_bind_is_refused() {
    let mut failed = Vec::new();
    for (addr, allow, want_ok) in [
        ("0.0.0.0:0", false, false),
        ("[::]:0", false, false),
        ("127.0.0.1:0", false, true),
        ("[::1]:0", false, true),
        ("localhost:0", false, true),
        ("0.0.0.0:0", true, true),
    ] {
        let r = transport::bind_with(addr, allow);
        let verdict = match &r {
            Ok(l) => format!("accepted, bound {}", l.local_addr().unwrap()),
            Err(e) => format!("refused: {e}"),
        };
        let over = if allow { " (with the override)" } else { "" };
        println!("{addr}{over} -> {verdict}");
        // `[::1]` may be absent on a host without IPv6; that is not this
        // gate's question, so only a *policy* refusal counts against it.
        let policy_refused =
            matches!(&r, Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied);
        if want_ok == policy_refused || (!want_ok && r.is_ok()) {
            failed.push(addr);
        }
    }
    assert!(failed.is_empty(), "wrong verdicts: {failed:?}");
}

/// One well-formed request on its own connection; the reply, or `None`
/// within `timeout`.
fn ask(addr: SocketAddr, id: u64, timeout: Duration) -> (TcpStream, Option<Value>) {
    let s = TcpStream::connect(addr).unwrap();
    let mut w = s.try_clone().unwrap();
    s.set_read_timeout(Some(timeout)).unwrap();
    let _ = writeln!(w, r#"{{"jsonrpc":"2.0","id":{id},"method":"ui.getTree"}}"#);
    let mut r = BufReader::new(s.try_clone().unwrap());
    let mut line = String::new();
    let v = match r.read_line(&mut line) {
        Ok(n) if n > 0 => serde_json::from_str(&line).ok(),
        _ => None,
    };
    (s, v)
}

/// **R14-F3.** A client that connects and says nothing does not lock a
/// second one out.
#[test]
fn an_idle_client_does_not_block_a_second() {
    let (addr, _) = server();
    let _idle = TcpStream::connect(addr).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    // A server serving one connection at a time never answers while the
    // idle one is open, so the wait is a hang ceiling, not a latency.
    let t = Instant::now();
    let (_b, reply) = ask(addr, 21, HANG);
    let ms = t.elapsed().as_millis();
    println!("answered: {} in {ms} ms / ceiling {} s", reply.is_some(), HANG.as_secs());
    assert_eq!(reply.map(|r| r["id"].clone()), Some(json!(21)), "the second client was not answered");
}

/// **R14-F3.** A line with no newline is refused at the cap rather than
/// grown by every byte sent. 8 MiB is sent (the plan's 2 MiB would sit
/// at the bound under the old `lines()`, whose buffer doubles to exactly
/// 2 MiB); growth is the peak of live heap bytes over the flood.
#[test]
fn a_line_without_newline_is_capped() {
    const FLOOD: usize = 8 << 20;
    let (addr, executed) = server();
    let base = LIVE.load(Ordering::SeqCst);
    PEAK.store(base, Ordering::SeqCst);
    let mut s = TcpStream::connect(addr).unwrap();
    s.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
    let chunk = vec![b'x'; 1 << 16];
    let mut sent = 0;
    while sent < FLOOD {
        match s.write(&chunk) {
            Ok(n) => sent += n,
            Err(_) => break,
        }
    }
    s.set_read_timeout(Some(HANG)).unwrap();
    let mut rest = Vec::new();
    let closed = match s.read_to_end(&mut rest) {
        Ok(_) => true,
        Err(e) => e.kind() == std::io::ErrorKind::ConnectionReset,
    };
    let grew = PEAK.load(Ordering::SeqCst).saturating_sub(base);
    println!(
        "sent {} KiB of one line; closed {closed}; grew {} KiB / bound 2048 KiB",
        sent >> 10,
        grew >> 10
    );
    assert!(closed, "the connection stayed open after {} KiB with no newline", sent >> 10);
    assert!(grew < 2 << 20, "grew {} KiB", grew >> 10);
    assert_eq!(executed.load(Ordering::SeqCst), 0);
    // Accept: a fresh connection is still answered.
    let (_c, reply) = ask(addr, 22, HANG);
    assert_eq!(reply.map(|r| r["id"].clone()), Some(json!(22)), "a fresh client after the flood");
}

/// The accept direction of the connection limit: sixteen at once are
/// all answered, and the seventeenth gets one `-32000` line.
#[test]
fn a_seventeenth_connection_is_refused_and_sixteen_answer() {
    let _alone = refusals_alone();
    let (addr, _) = server();
    let held: Vec<TcpStream> = (0..transport::MAX_CONNECTIONS).map(|_| TcpStream::connect(addr).unwrap()).collect();
    std::thread::sleep(Duration::from_millis(100));
    let (_extra, reply) = ask(addr, 99, HANG);
    let code = reply.as_ref().map(|r| r["error"]["code"].clone());
    println!("17th connection -> {reply:?}");
    assert_eq!(code, Some(json!(-32000)), "the 17th connection was not refused");
    let mut answered = 0;
    for (k, s) in held.iter().enumerate() {
        let mut w = s.try_clone().unwrap();
        writeln!(w, r#"{{"jsonrpc":"2.0","id":{k},"method":"ui.getTree"}}"#).unwrap();
        s.set_read_timeout(Some(HANG)).unwrap();
        let mut line = String::new();
        if BufReader::new(s.try_clone().unwrap()).read_line(&mut line).is_ok_and(|n| n > 0) {
            answered += 1;
        }
    }
    println!("held connections answered: {answered} / {}", transport::MAX_CONNECTIONS);
    assert_eq!(answered, transport::MAX_CONNECTIONS);
    // And a slot comes back when one closes: a connection's thread gives
    // its slot back when it sees the close, so a request made before that
    // is refused. Asked again until answered, where a 100 ms sleep
    // guessed at how long that takes (docs/results-load-independence.md).
    drop(held);
    let t = Instant::now();
    let mut again = None;
    while t.elapsed() < HANG {
        let (_d, r) = ask(addr, 100, HANG);
        if r.as_ref().is_some_and(|r| r["id"] == json!(100)) {
            again = r;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    println!("a freed slot answered after {:?}", t.elapsed());
    assert_eq!(again.map(|r| r["id"].clone()), Some(json!(100)), "slots were not given back");
}

/// **A failed bind ends the process with status 3** — M42/T42.1
/// (`docs/plan-drive-identity.md` §2.2, R18-F1). Until then the socket
/// thread logged `agent: cannot bind` and returned, the window kept
/// running without an endpoint, and whatever already held the port was
/// driven in its place.
///
/// Run in a child: the test binary re-executes itself with
/// `FULGURITE_BIND_CHILD` naming a port this test already holds. The child
/// models a window — `serve_addr` on a thread, the main thread carrying
/// on — so a bind that only returns shows as a child still running.
#[test]
fn a_failed_bind_exits_3() {
    if let Ok(addr) = std::env::var("FULGURITE_BIND_CHILD") {
        std::thread::spawn(move || transport::serve_addr(&addr, |_req: Value| None));
        std::thread::sleep(Duration::from_secs(120));
        return;
    }
    let held = transport::bind("127.0.0.1:0").expect("bind");
    let addr = held.local_addr().unwrap().to_string();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "a_failed_bind_exits_3", "--nocapture", "--test-threads=1"])
        .env("FULGURITE_BIND_CHILD", &addr)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn the child");
    let t0 = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break s;
        }
        // A hang ceiling: a child that exits does so as soon as it has
        // started, which a loaded machine can take seconds to do.
        if t0.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("child still running after 60 s: a bind on {addr}, which this test holds, did not exit");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let mut err = String::new();
    child.stderr.take().unwrap().read_to_string(&mut err).unwrap();
    println!("child on held {addr}: {status}, stderr {:?}", err.trim());
    assert_eq!(status.code(), Some(transport::BIND_FAILED), "{status}: {err}");
    assert!(err.contains(&format!("cannot bind {addr}")), "the address is not named: {err}");
    drop(held);
}

/// The accept direction: a bind on a free port serves.
///
/// The port is found by binding `:0` and dropping it, so something else
/// on the machine can take it before `serve_addr` binds -- and a failed
/// bind *exits the process* with 3 (that is the contract the test above
/// pins). Served in-process, that race killed this whole binary with a
/// bare "exit status: 3" (CI at 89e3f7d). So the server is a child, as in
/// `a_failed_bind_exits_3`, and a child that exits 3 means the port was
/// lost: a fresh one is tried, up to five, and each loss is printed.
#[test]
fn a_bind_on_a_free_port_serves() {
    if let Ok(addr) = std::env::var("FULGURITE_SERVE_CHILD") {
        std::thread::spawn(move || {
            transport::serve_addr(&addr, |req: Value| Some(json!({ "jsonrpc": "2.0", "id": req["id"], "result": 1 })))
        });
        std::thread::sleep(Duration::from_secs(120));
        return;
    }
    for attempt in 1..=5 {
        let port = transport::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let addr = format!("127.0.0.1:{port}");
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "a_bind_on_a_free_port_serves", "--nocapture", "--test-threads=1"])
            .env("FULGURITE_SERVE_CHILD", &addr)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawn the child");
        let t0 = Instant::now();
        let s = loop {
            if let Some(st) = child.try_wait().unwrap() {
                assert_eq!(st.code(), Some(transport::BIND_FAILED), "the server child died: {st}");
                break None;
            }
            match TcpStream::connect(&addr) {
                Ok(s) => break Some(s),
                Err(_) if t0.elapsed() < Duration::from_secs(60) => std::thread::sleep(Duration::from_millis(10)),
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("nothing served on {addr}: {e}");
                }
            }
        };
        let Some(mut s) = s else {
            println!("attempt {attempt}: {addr} was taken before the child bound it (exit 3); trying another");
            continue;
        };
        // Whatever took the port may accept and never answer: a reply
        // must come within the hang ceiling, and none from a child that
        // exited 3 is a lost port, not a failure.
        s.set_read_timeout(Some(HANG)).unwrap();
        s.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"x\"}\n").unwrap();
        let mut line = String::new();
        let read = BufReader::new(s).read_line(&mut line);
        let _ = child.kill();
        let st = child.wait().unwrap();
        if read.is_err() || line.is_empty() {
            assert_eq!(st.code(), Some(transport::BIND_FAILED), "no answer on {addr}, and the server child {st}");
            println!("attempt {attempt}: {addr} answered nothing and the child exited 3 -- the port was taken; trying another");
            continue;
        }
        println!("served on {addr} (attempt {attempt}): {}", line.trim());
        assert!(line.contains("\"result\":1"), "{line}");
        return;
    }
    panic!("five free ports were all taken before the child could bind one");
}


// ---- R-agent-6: refusals are bounded in time and in number (M91) -----

/// Fill a server's sixteen slots, so every further connection is refused.
fn full_server() -> (SocketAddr, Vec<TcpStream>) {
    let (addr, _) = server();
    let held: Vec<TcpStream> = (0..transport::MAX_CONNECTIONS).map(|_| TcpStream::connect(addr).unwrap()).collect();
    std::thread::sleep(Duration::from_millis(100));
    (addr, held)
}

/// One byte every 50 ms on each of `clients` until a write fails or
/// `for_` passes: the drip that kept a refusal reading, since each read
/// waited 250 ms afresh and the budget was 64 KiB. Answers how long each
/// one stayed open, and the most refusal threads alive at once.
fn drip(clients: &mut [TcpStream], for_: Duration) -> (Vec<Duration>, usize) {
    let t = Instant::now();
    let mut open: Vec<Option<Duration>> = vec![None; clients.len()];
    let mut peak = 0;
    while t.elapsed() < for_ && open.iter().any(Option::is_none) {
        for (k, c) in clients.iter_mut().enumerate() {
            if open[k].is_none() && c.write_all(b" ").is_err() {
                open[k] = Some(t.elapsed());
            }
        }
        peak = peak.max(transport::refusing());
        std::thread::sleep(Duration::from_millis(50));
    }
    (open.into_iter().map(|o| o.unwrap_or(t.elapsed())).collect(), peak)
}

/// **A refusal ends on a wall-clock deadline** — M91, R-agent-6. The
/// bound is 10 s against a 250 ms deadline ([`transport::REFUSE_FOR`]):
/// the defect held a refusal for hours, and 10 s is past anything load
/// adds to a quarter-second sleep, where 1 s was not
/// (docs/results-load-independence.md).
/// `refuse` drains what the peer is still sending before it drops the
/// socket, so the reply is not lost to a reset; it bounded each *read* at
/// 250 ms and the total at 64 KiB, so a client sending a byte every 50 ms
/// held a refusal thread for an hour. `a_seventeenth_connection_...`
/// sent one request and read, which ends the drain at once.
#[test]
fn a_dripping_client_does_not_hold_a_refusal() {
    let _alone = refusals_alone();
    let (addr, _held) = full_server();
    let mut c = [TcpStream::connect(addr).unwrap()];
    let (open, _) = drip(&mut c, Duration::from_secs(15));
    println!(
        "a refused connection dripping a byte per 50 ms stayed open {} ms / bound 10000 ms (deadline {} ms)",
        open[0].as_millis(),
        transport::REFUSE_FOR.as_millis()
    );
    assert!(open[0] < Duration::from_secs(10), "a dripping client held its refusal for {} ms", open[0].as_millis());
}

/// **Refusal threads are capped** — M91, R-agent-6. Every connection
/// past the sixteenth spawned a thread to refuse it, with no bound, so
/// drip-feeding clients could pin as many threads as they could open
/// connections.
#[test]
fn refusal_threads_are_capped() {
    let _alone = refusals_alone();
    let (addr, _held) = full_server();
    let mut clients: Vec<TcpStream> = (0..48).map(|_| TcpStream::connect(addr).unwrap()).collect();
    let (_, peak) = drip(&mut clients, Duration::from_millis(1500));
    println!("48 dripping refused connections: at most {peak} refusal threads at once / bound {}", transport::MAX_REFUSALS);
    assert!(peak <= transport::MAX_REFUSALS, "{peak} refusal threads at once");
}

/// **A reply handed over just before the process ends still arrives** —
/// M92/T92.100, R-g-close-72. The window answers `app.quit`, leaves its
/// loop and returns from `main`; the reply is written by the connection's
/// thread, after the handler returns, so an exit in between lost it (2 of
/// 35 loaded drives read a closed connection from a process that exited
/// 0). The window calls [`transport::drain`] before it ends.
///
/// Deterministic, where the drives were not: the child's one reply is
/// 16 MiB, more than loopback's socket buffers hold, and this side reads
/// nothing for half a second, so the write is still blocked when the
/// child's handler has returned and its `main` would end. Without the
/// drain the child is gone and this reads a short reply.
#[test]
fn a_reply_handed_over_before_the_process_ends_arrives() {
    use std::process::{Command, Stdio};
    const LEN: usize = 16 << 20;
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "quit_child", "--include-ignored", "--nocapture", "--test-threads=1"])
        .env("FULGURITE_TEST_QUIT_CHILD", "1")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let port = loop {
        let mut line = String::new();
        assert!(out.read_line(&mut line).unwrap() > 0, "the child printed no port");
        // libtest prints "test quit_child ... " with no newline first.
        if let Some(at) = line.find("quit-child: port ") {
            break line[at + "quit-child: port ".len()..].trim().parse::<u16>().unwrap();
        }
    };
    let s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let mut w = s.try_clone().unwrap();
    w.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"app.quit\"}\n").unwrap();
    std::thread::sleep(Duration::from_millis(500));
    let mut reply = Vec::new();
    let _ = BufReader::new(s).read_to_end(&mut reply);
    let mut rest = String::new();
    let _ = out.read_to_string(&mut rest);
    let status = child.wait().unwrap();
    println!("reply: {} B of a {LEN} B result; child: {status}, said {:?}", reply.len(), rest.trim());
    assert!(rest.contains("quit-child: answered"), "the child's handler never ran: {rest:?}");
    assert!(status.success(), "the child failed: {status}");
    let v: Value = serde_json::from_slice(&reply)
        .unwrap_or_else(|e| panic!("the reply was cut short at {} B: the process ended before it was written ({e})", reply.len()));
    assert_eq!(v["result"]["pad"].as_str().map(str::len), Some(LEN));
}

/// The child of the test above: one answer, then the process ends as the
/// window's does after `app.quit`.
#[test]
#[ignore = "the child process of a_reply_handed_over_before_the_process_ends_arrives"]
fn quit_child() {
    if std::env::var_os("FULGURITE_TEST_QUIT_CHILD").is_none() {
        return;
    }
    let listener = transport::bind("127.0.0.1:0").expect("bind");
    println!("quit-child: port {}", listener.local_addr().unwrap().port());
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    std::thread::spawn(move || {
        transport::serve(listener, move |req: Value| {
            let pad = "x".repeat(16 << 20);
            let _ = tx.send(());
            Some(json!({ "jsonrpc": "2.0", "id": req["id"], "result": { "ok": true, "pad": pad } }))
        })
    });
    rx.recv().unwrap();
    println!("quit-child: answered");
    // The handler has returned; its reply is the connection thread's now.
    std::thread::sleep(Duration::from_millis(50));
    let drained = transport::drain(Duration::from_secs(5));
    println!("quit-child: drained {drained}");
    std::process::exit(0);
}
