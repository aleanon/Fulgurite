//! **Two window processes on one `target/reload` never share a copy** --
//! M94/T94.24, R-h-close-44 (`docs/results-review-282f4ac4.md` §7).
//!
//! Every window process of one binary rebuilds into the same directory
//! (`exe/../reload`, the window's `hot::crate_at`), and each numbered its
//! copies from `-hot-1` with a counter that is process-wide, not
//! machine-wide. So two hot windows running at once wrote one name: the
//! second's rename replaced the first's pending library with its own
//! bytes, and the first's superseded-pending unlink deleted the second's,
//! whose swap then failed to open a file that was gone.
//!
//! Two real processes drive the real `Reloader::outcome`. The order is
//! set up over the child's stdin and stdout, not timed: A queues a build,
//! then B queues one, then A queues a second (superseding its first),
//! and only then does B look at its own pending copy.

#![cfg(feature = "window")]

use fulgurite_reload::hot::{stage, Outcome, Reloader};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CHILD: &str = "FULGURITE_COPIES_CHILD";
const NAME: &str = "two_processes_on_one_directory_never_share_a_copy";
/// What marks the child's answers. Searched for inside a line, not at
/// its start: libtest prints `test <name> ... ` before the test runs,
/// with no newline, so the first answer shares that line.
const TAG: &str = "copies: ";

fn queue(r: &mut Reloader, lib: &Path, bytes: &[u8]) -> PathBuf {
    std::fs::write(lib, bytes).unwrap();
    r.outcome(stage(Outcome::Built(lib.to_path_buf())));
    assert!(r.error.is_none(), "setup: the build was not queued: {:?}", r.error);
    r.pending().expect("setup: a build with new bytes waits to swap").to_path_buf()
}

/// Process B: queue one build, say where, and when told, say whether
/// that copy still holds B's bytes.
fn child(dir: PathBuf) {
    let mut lines = std::io::stdin().lock().lines();
    let mut r = Reloader::new();
    let _ = lines.next(); // A has queued its first build
    let mine = queue(&mut r, &dir.join("libapp.so"), b"B-build-1");
    // Written to stdout itself, not through `println!`, which a test
    // harness may capture whatever its flags say.
    let mut out = std::io::stdout();
    writeln!(out, "{TAG}{}", mine.display()).unwrap();
    out.flush().unwrap();
    let _ = lines.next(); // A has superseded its first build
    let held = std::fs::read(&mine).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_else(|e| format!("<{e}>"));
    writeln!(out, "{TAG}{held}").unwrap();
    out.flush().unwrap();
}

#[test]
fn two_processes_on_one_directory_never_share_a_copy() {
    if let Ok(dir) = std::env::var(CHILD) {
        return child(PathBuf::from(dir));
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("copy-names-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let lib = dir.join("libapp.so");

    let mut b = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", NAME, "--nocapture", "--test-threads", "1"])
        .env(CHILD, &dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the child process");
    let mut to_b = b.stdin.take().unwrap();
    let mut from_b = BufReader::new(b.stdout.take().unwrap()).lines().map_while(Result::ok);
    let mut answer = move || {
        from_b.find_map(|l| l.split_once(TAG).map(|(_, a)| a.to_string())).expect("the child answered")
    };

    let mut a = Reloader::new();
    let a1 = queue(&mut a, &lib, b"A-build-1");
    writeln!(to_b, "go").unwrap();
    let b1 = PathBuf::from(answer());
    let a1_holds = String::from_utf8_lossy(&std::fs::read(&a1).unwrap()).into_owned();
    println!("A pending {}\nB pending {}\nA's pending holds {a1_holds:?}", a1.display(), b1.display());

    // A's second build supersedes its first, which unlinks it.
    let a2 = queue(&mut a, &lib, b"A-build-2");
    writeln!(to_b, "next").unwrap();
    let b1_holds = answer();
    let _ = b.wait();
    println!("A pending {} after its second build; B's pending holds {b1_holds:?}", a2.display());

    assert_ne!(a1, b1, "two processes named their pending copies alike");
    assert_eq!(a1_holds, "A-build-1", "A's pending copy holds another process's bytes");
    assert_eq!(b1_holds, "B-build-1", "A's superseded-pending unlink took B's pending copy");
    // A's own copies still go when A does: the process id that keeps the
    // names apart means a restart no longer writes over them.
    assert!(a2.exists(), "setup: A's second build is pending");
    drop(a);
    assert!(!a2.exists(), "a dropped Reloader left its pending copy {}", a2.display());
    let _ = std::fs::remove_dir_all(&dir);
}
