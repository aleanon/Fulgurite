//! **The agent endpoint's one transport** — M39/T39.1
//! (`docs/plan-agent-transport.md`).
//!
//! Newline-delimited JSON-RPC 2.0 over TCP: one JSON object per line in,
//! one per line out. Lumen's `run-agent` protocol, so its client works
//! unchanged. Every server in the workspace — the turnkey window's
//! (`fulgurite_winit::agent::serve`), which since M60 is also the
//! tally's — calls [`serve_addr`](crate::transport::serve_addr), and `scripts/check_one_agent_server.sh` refuses a
//! second `TcpListener::bind` anywhere outside tests.
//!
//! # What it refuses, and why that is framing and not policy
//!
//! **A line that is not a JSON object ends the connection**, after one
//! error reply. Nothing reads an `Origin` or a `Host` header, because
//! nothing reads headers at all: every way a web page can reach a local
//! port — `fetch`, a form, a beacon, a WebSocket upgrade, DNS rebinding —
//! begins with an HTTP request line, and an HTTP method token cannot
//! begin a JSON object. So nothing after that line runs.
//!
//! Until M39 both servers answered an unparsable line with `-32700` and
//! **kept reading**: an HTTP request's request line and headers each drew
//! an error, and the body a page chose then executed. A `text/plain`
//! `no-cors` POST is a CORS simple request, so no preflight stopped it
//! (R14-F1, `docs/results-deep-review.md`). What a real browser sends,
//! and what each vector executed before and after, is
//! `docs/results-agent-transport.md`.
//!
//! When the refused line looks like HTTP the reply says so
//! (`-32600`, "this is a JSON-RPC line protocol, not HTTP"). That check is
//! **only a message** — close-on-error alone carries the refusal, which
//! T39.1's injections showed by removing each mechanism separately.
//!
//! **Out of scope:** another process running as the same user, which can
//! already `ptrace` the application. A per-session token is deferred, not
//! rejected — the plan's §4 names what reopens it.
//!
//! # What it does not do
//!
//! It never sees a tree. The handler a server passes owns the step that
//! reaches one, and the thread rule that goes with it: the window's
//! handler sends each request to the event loop and waits for the reply,
//! so no thread but the loop's touches the tree. Envelope validation —
//! `jsonrpc`, `id`, `method` — is the dispatcher's, so an in-process
//! caller gets it too.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

use serde_json::{json, Value};

/// Answer one request. `None` when whatever answers requests is gone —
/// the event loop has exited — which closes the connection.
///
/// `Clone`, because each connection gets its own copy.
pub trait Handler: FnMut(Value) -> Option<Value> + Clone + Send + 'static {}
impl<F: FnMut(Value) -> Option<Value> + Clone + Send + 'static> Handler for F {}

/// The environment variable that lets [`bind`] take a non-loopback
/// address (M39/T39.2).
pub const ALLOW_REMOTE: &str = "FULGURITE_AGENT_ALLOW_REMOTE";

/// Bind the agent's listener — **loopback only**, unless
/// `FULGURITE_AGENT_ALLOW_REMOTE=1` is set (M39/T39.2, R14-F2).
///
/// Every address `addr` resolves to must be loopback: `127.0.0.1`,
/// `[::1]` and `localhost` are accepted, `0.0.0.0` and `[::]` are
/// refused with an error naming the override. Before M39 whatever was
/// asked for was bound, so `0.0.0.0:<port>` served the tree and every
/// `input.*` method to the LAN with a single line on stderr. With the
/// override the bind goes ahead and says, on stderr, which interfaces it
/// is on and that the endpoint has no authentication.
pub fn bind(addr: &str) -> std::io::Result<TcpListener> {
    bind_with(addr, std::env::var(ALLOW_REMOTE).is_ok_and(|v| v == "1"))
}

/// [`bind`] with the override given rather than read from the
/// environment — for a test, which cannot set a process-wide variable
/// without racing the tests beside it.
pub fn bind_with(addr: &str, allow_remote: bool) -> std::io::Result<TcpListener> {
    use std::net::ToSocketAddrs;
    let resolved: Vec<_> = addr.to_socket_addrs()?.collect();
    let remote: Vec<_> = resolved.iter().filter(|a| !a.ip().is_loopback()).collect();
    if !remote.is_empty() {
        if !allow_remote {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!(
                    "`{addr}` is not a loopback address ({remote:?}); the agent endpoint has no \
                     authentication, so it binds loopback only. Set {ALLOW_REMOTE}=1 to serve it \
                     to other machines anyway"
                ),
            ));
        }
        eprintln!(
            "agent: WARNING: {ALLOW_REMOTE}=1 -- serving on {remote:?}, which other machines can \
             reach. The endpoint has NO AUTHENTICATION: anyone who can connect can read the tree \
             and drive the application"
        );
    }
    TcpListener::bind(&resolved[..])
}

/// The exit status of a process whose agent endpoint could not bind
/// (M42/T42.1): distinct from a panic (101) and from a kill (143).
pub const BIND_FAILED: i32 = 3;

/// Bind `addr` and serve on it until the process ends, reporting on
/// stderr.
///
/// **A failed bind ends the process with status [`BIND_FAILED`]** (M42/
/// T42.1, `docs/plan-drive-identity.md` §2.2), after printing the address
/// and the reason — M39/T39.2's loopback refusal included. Until M42 it
/// was reported and returned, and the window kept running without an
/// endpoint: a leftover window holding the port then answered every
/// request meant for this one, and both legs of a two-strategy drive
/// drove the same stranger and passed (R18-F1). A window built with an
/// endpoint that cannot serve it misleads whoever asked for the endpoint.
/// The fix for two windows on one port is `FULGURITE_AGENT_ADDR`.
pub fn serve_addr(addr: &str, handler: impl Handler) {
    let listener = match bind(addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("agent: cannot bind {addr}: {e} -- exiting with status {BIND_FAILED}");
            std::process::exit(BIND_FAILED);
        }
    };
    eprintln!("agent: listening on {addr}");
    serve(listener, handler);
}

/// Most connections served at once (M39/T39.3). The next one gets one
/// `-32000` line and is closed.
pub const MAX_CONNECTIONS: usize = 16;

/// Longest line read, newline included (M39/T39.3). A longer one gets
/// `-32600` and the connection is closed, so the worst case is bounded at
/// `MAX_CONNECTIONS × MAX_LINE`. The largest legitimate request is
/// `input.type` at its character cap, a few tens of KiB even escaped.
pub const MAX_LINE: usize = 1 << 20;

/// Most threads refusing an over-limit connection at once, across every
/// server in the process (M91, R-agent-6). Past it, a connection is
/// closed without a reply. Each refusal ends within [`REFUSE_FOR`], so
/// this bounds the threads a flood of connections can pin.
pub const MAX_REFUSALS: usize = 16;

/// How long a refusal may drain what its peer still sends, in all
/// (M91, R-agent-6): a wall-clock deadline, not a per-read timeout.
pub const REFUSE_FOR: std::time::Duration = std::time::Duration::from_millis(250);

/// Refusal threads alive now, across every server in the process — for
/// a test of their bound (M91, R-agent-6).
pub fn refusing() -> usize {
    REFUSING.load(std::sync::atomic::Ordering::SeqCst)
}

static REFUSING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Requests read and not yet answered on the wire, across every server in
/// the process: counted from the line read to its reply's last byte
/// written, or to the handler's `None`.
static ANSWERING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Holds one request in [`ANSWERING`] however its connection's turn ends.
struct Answering;
impl Answering {
    fn start() -> Self {
        ANSWERING.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Answering
    }
}
impl Drop for Answering {
    fn drop(&mut self) {
        ANSWERING.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// **Wait for every reply already handed over to reach the wire**, up to
/// `within` (M92/T92.100, R-g-close-72). `true` when none is left.
///
/// A handler's reply is written by the connection's thread after the
/// handler returns, so a process that ends right after answering -- the
/// window answering `app.quit` and leaving its loop -- could end before
/// that write: the client read a closed connection, though the process
/// exited 0 (2 of 35 loaded drives). A process that serves the agent
/// calls this before it ends. A request whose answerer has gone (the
/// loop exited, so the handler returns `None`) counts as finished, so
/// this does not wait on clients that are only connected.
pub fn drain(within: std::time::Duration) -> bool {
    let until = std::time::Instant::now() + within;
    loop {
        if ANSWERING.load(std::sync::atomic::Ordering::SeqCst) == 0 {
            return true;
        }
        if std::time::Instant::now() >= until {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// Serve an already-bound listener: **a thread per connection**, up to
/// [`MAX_CONNECTIONS`] at once (M39/T39.3).
///
/// Until M39 connections were served one at a time, to EOF, so an idle
/// client locked every other client out (R14-F3). Concurrent connections
/// share no new state: every request still goes through the handler, and
/// the window's handler serialises them on the event loop.
pub fn serve(listener: TcpListener, handler: impl Handler) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    /// Gives a connection's slot back however its thread ends.
    struct Slot(Arc<AtomicUsize>);
    impl Drop for Slot {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }
    let live = Arc::new(AtomicUsize::new(0));
    for mut stream in listener.incoming().flatten() {
        if live.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
            live.fetch_sub(1, Ordering::SeqCst);
            // Off the accept thread, because closing cleanly waits —
            // and **capped** (M91, R-agent-6): a thread per refusal had no
            // bound, so clients that opened connections and drip-fed them
            // pinned as many threads as they could open. Past the cap the
            // connection is dropped unanswered.
            if REFUSING.fetch_add(1, Ordering::SeqCst) >= MAX_REFUSALS {
                REFUSING.fetch_sub(1, Ordering::SeqCst);
                continue;
            }
            let spawned = std::thread::Builder::new().spawn(move || {
                refuse(&mut stream, refusal(-32000, "too many agent connections"));
                REFUSING.fetch_sub(1, Ordering::SeqCst);
            });
            if spawned.is_err() {
                REFUSING.fetch_sub(1, Ordering::SeqCst);
            }
            continue;
        }
        let slot = Slot(live.clone());
        let handler = handler.clone();
        let spawned = std::thread::Builder::new().name("fulgurite-agent-conn".into()).spawn(move || {
            let _slot = slot;
            connection(stream, handler);
        });
        // A refused spawn drops the closure, and with it the slot.
        if let Err(e) = spawned {
            eprintln!("agent: cannot start a connection thread: {e}");
        }
    }
}

/// One connection: a line at a time until EOF, a refused line, or a
/// handler that has gone away.
fn connection(stream: TcpStream, mut handler: impl Handler) {
    let Ok(mut out) = stream.try_clone() else { return };
    let mut reader = BufReader::new(stream);
    let mut line = Vec::new();
    loop {
        line.clear();
        // **Bounded** (M39/T39.3): `lines()` grew a line with no newline
        // by every byte sent (R14-F3).
        // line-break: the wire frames each request by LF (newline-delimited JSON), not a line of text a field lays out
        let n = match (&mut reader).take(MAX_LINE as u64).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(n) => n,
        };
        if n == MAX_LINE && line.last() != Some(&b'\n') {
            refuse(&mut out, refusal(-32600, "line exceeds 1 MiB; the connection is closed"));
            return;
        }
        let text = line.trim_ascii();
        if text.is_empty() {
            continue;
        }
        let req = match serde_json::from_slice::<Value>(text) {
            Ok(v @ Value::Object(_)) => v,
            parsed => {
                // Only a message: the `return` below refuses it anyway.
                if looks_like_http(text) {
                    refuse(&mut out, refusal(-32600, HTTP_REFUSAL));
                    return;
                }
                let reply = match parsed {
                    Ok(Value::Array(_)) => refusal(-32600, "batches are not supported: send one request per line"),
                    Ok(_) => refusal(-32600, "a request is a JSON object, one per line"),
                    Err(e) => refusal(-32700, &format!("parse error: {e}")),
                };
                refuse(&mut out, reply);
                // **Close on error.** This, not the HTTP check above, is
                // what keeps a browser's body from running (R14-F1).
                return;
            }
        };
        let answering = Answering::start();
        let Some(resp) = handler(req) else { return };
        if send_line(&mut out, &resp).is_err() {
            return;
        }
        drop(answering);
    }
}

const HTTP_REFUSAL: &str = "this is a JSON-RPC line protocol, not HTTP: send one JSON object per line \
                            (see scripts/agent_client.py); the connection is closed";

/// Write a refusal and end the connection so that the reply **arrives**.
///
/// Dropping a socket whose peer's bytes are still unread sends a reset,
/// and on Linux a reset discards what the peer had received but not yet
/// read — the refusal with it. The 17th-connection gate saw exactly that:
/// the client had sent its request, the server closed at once, and the
/// client read an error instead of `-32000`. So: send the reply, half
/// close, and read what the peer is still sending, for at most
/// [`REFUSE_FOR`] **in all** and 64 KiB, before the socket drops.
///
/// In all, since M91 (R-agent-6): the bound was 250 ms *per read*, so a
/// peer sending a byte every 200 ms kept a refusal reading until its
/// 64 KiB ran out — 65,536 one-byte reads, about three and a half hours.
fn refuse(out: &mut TcpStream, reply: Value) {
    use std::net::Shutdown;
    let _ = send_line(out, &reply);
    let _ = out.shutdown(Shutdown::Write);
    let until = std::time::Instant::now() + REFUSE_FOR;
    let mut sink = [0u8; 4096];
    let mut left = 64 << 10;
    while left > 0 {
        let rest = until.saturating_duration_since(std::time::Instant::now());
        if rest.is_zero() || out.set_read_timeout(Some(rest)).is_err() {
            break;
        }
        match out.read(&mut sink) {
            Ok(0) | Err(_) => break,
            Ok(n) => left -= n.min(left),
        }
    }
}

/// **One write per line.** `writeln!` on the bare stream sends a
/// `Value`'s `Display` output in the pieces it writes and the newline
/// apart, and Nagle holds the last small segment until the peer's delayed
/// ACK -- about 40 ms on every request, whatever it did, which was most
/// of every live drive's wall time (`a_reply_is_not_held_for_an_ack`).
fn send_line(out: &mut TcpStream, v: &Value) -> std::io::Result<()> {
    let mut buf = v.to_string();
    buf.push('\n');
    out.write_all(buf.as_bytes())
}

fn refusal(code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": null, "error": { "code": code, "message": message } })
}

/// Whether a refused line is an HTTP request line — it starts with a
/// method token, or names an HTTP version.
fn looks_like_http(line: &[u8]) -> bool {
    const METHODS: [&[u8]; 10] =
        [b"GET ", b"POST ", b"PUT ", b"DELETE ", b"HEAD ", b"OPTIONS ", b"PATCH ", b"CONNECT ", b"TRACE ", b"PRI "];
    METHODS.iter().any(|m| line.starts_with(m)) || line.windows(6).any(|w| w == b" HTTP/")
}
