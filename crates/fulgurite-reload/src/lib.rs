//! The hot-reload FFI surface, in its own crate.
//!
//! Separate from `fulgurite` for one reason: this is `unsafe` by
//! nature — raw pointers and lengths across a dylib boundary — and the
//! core crate's standing invariant is that it contains none at all,
//! enforced by `scripts/check_no_unsafe.sh` over `crates/*/src`. Putting
//! the shims in `fulgurite::reload` would have meant weakening that
//! check to allow a `cfg`-gated exception, which is how a gate stops
//! meaning anything (`docs/plan-review-fixes.md` F6.7).
//!
//! The symbol *names* stay in the core, in
//! [`fulgurite::reload::symbols`], because they are byte strings and
//! the loader needs them without taking on this crate.
//!
//! ```ignore
//! fulgurite_reload::export_reloadable_app!(Session, Session::build);
//! ```
// **On Android, clippy 1.94 reports every `const { .. }` initializer of a
// `thread_local!` as one that "can be made `const`"**, from inside std's
// expansion of the macro for that target (M92/T92.50, R-g-close-54). The
// lint is allowed there and nowhere else, so a real miss still fails the
// desktop's clippy.
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

/// Emit the `extern "C"` shims a reloadable app must export.
///
/// ```ignore
/// export_reloadable_app!(Session, Session::build);
/// ```
///
/// The second argument is the **boot function**, `fn() -> Session`, from
/// this build's code (M49/T49.4): `hot_new` calls it. It used to call
/// `Reloadable::fresh`, which the derive routed to `Application::build` —
/// a constructor trait nothing else used.
///
/// Replaces about 90 lines of hand-written FFI per app, and — more to
/// the point — makes the size-probe protocol one implementation rather
/// than three. The two fixtures already implemented it differently: the
/// host skipped the probe for one of the five calls, which is how an
/// oversized fallback log came to panic *after* the log had been drained
/// (`docs/plan-review-fixes.md` F6.7, F1.7).
///
/// Only the four lifecycle entry points and `hot_take_panic` are
/// generated, and each lifecycle shim catches a panic inside the library
/// ([`mod@panic`]). An app's own verbs — `hot_bump`, `hot_set_title` — are
/// app-specific and stay hand-written; there is nothing to share there,
/// except that a verb which runs application code wraps its body in
/// [`panic::guard`](crate::panic::guard), as `fixtures/hot-app`'s `hot_frame` does.
#[macro_export]
macro_rules! export_reloadable_app {
    ($ty:ty, $boot:expr) => {
        /// The application, built by this dylib's boot function.
        ///
        /// # Safety
        /// The returned pointer must be passed only to this build's
        /// other entry points, and freed only via `hot_drop`.
        #[no_mangle]
        pub unsafe extern "C" fn hot_new() -> *mut ::core::ffi::c_void {
            // Null on a panic in the boot; the report is in `hot_take_panic`.
            $crate::panic::guard(::core::ptr::null_mut(), || {
                let boot: fn() -> $ty = $boot;
                $crate::raw::give(boot())
            })
        }

        /// Drop the tree while this dylib is still loaded — step 2 of
        /// §7's sequence.
        ///
        /// # Safety
        /// `p` must come from this build's `hot_new` and not be used
        /// afterwards, or be null, which does nothing (M49/T49.2).
        #[no_mangle]
        pub unsafe extern "C" fn hot_drop(p: *mut ::core::ffi::c_void) {
            if let ::core::option::Option::Some(b) = unsafe { $crate::raw::take::<$ty>(p) } {
                $crate::panic::guard((), move || drop(b));
            }
        }

        /// Serialize the keep half into a host-owned buffer.
        ///
        /// # Safety
        /// `p` must come from this build's `hot_new`, or be null, which
        /// answers `usize::MAX` (M49/T49.2); `(buf, cap)` must be a valid
        /// writable range or `(null, 0)` to size.
        #[no_mangle]
        pub unsafe extern "C" fn hot_save(
            p: *mut ::core::ffi::c_void,
            buf: *mut u8,
            cap: usize,
        ) -> usize {
            let ::core::option::Option::Some(app) = (unsafe { $crate::raw::get::<$ty>(p) }) else {
                return usize::MAX;
            };
            // `usize::MAX` on a panic in `save()`: no buffer is that large.
            let Some(bytes) = $crate::panic::guard(None, || {
                Some(::fulgurite::reload::to_vec(&::fulgurite::reload::Reloadable::save(app)))
            }) else {
                return usize::MAX;
            };
            unsafe { $crate::raw::copy_out(&bytes, buf, cap) }
        }

        /// Graft saved bytes onto this build's fresh tree.
        ///
        /// Returns 0 on success, 1 when the bytes are not a saved state
        /// (`(null, 0)` included — M49/T49.2) or `p` is null, and 2 on a
        /// panic in `restore()`.
        ///
        /// # Safety
        /// `p` must come from this build's `hot_new`, or be null;
        /// `(ptr, len)` must be a valid readable range, or have a null
        /// `ptr`, which reads as empty.
        #[no_mangle]
        pub unsafe extern "C" fn hot_restore(
            p: *mut ::core::ffi::c_void,
            ptr: *const u8,
            len: usize,
        ) -> i32 {
            let bytes = unsafe { $crate::raw::bytes(ptr, len) };
            let ::core::option::Option::Some(app) = (unsafe { $crate::raw::get_mut::<$ty>(p) }) else {
                return 1;
            };
            match ::fulgurite::reload::from_slice(bytes) {
                ::core::option::Option::Some(v) => {
                    // 2 on a panic in `restore()`.
                    $crate::panic::guard(2, || {
                        ::fulgurite::reload::Reloadable::restore(app, &v);
                        0
                    })
                }
                ::core::option::Option::None => 1,
            }
        }

        /// Drain the report of the last panic a shim caught — M36/T36.4.
        /// Two-call protocol, as `hot_save`; zero means none.
        ///
        /// # Safety
        /// `(buf, cap)` must be a valid writable range or `(null, 0)`.
        #[no_mangle]
        pub unsafe extern "C" fn hot_take_panic(buf: *mut u8, cap: usize) -> usize {
            unsafe { $crate::panic::take(buf, cap) }
        }
    };
}


#[doc(hidden)]
pub mod raw;

#[cfg(test)]
mod shim_tests;

pub mod panic;

/// **The ABI stamp** — M37/T37.0 (`docs/plan-window-reload.md` §2.3).
///
/// A window loader borrows a hot library's values in place — its display
/// list, its trait objects — rather than copying them as bytes, because
/// a stable encoding cost more than the frame's own noise
/// (`docs/step4-hot-reload.md`, T37.0). That is sound only while both
/// images lay out every crossing type identically, which Rust promises
/// for one compiler, one source and one feature set, and nothing else.
/// So each image describes its build as `name=value` lines, and the
/// loader refuses a library whose lines differ from its own, **naming
/// the first field that differs**.
///
/// "One source" is checked, not assumed (M49/T49.1): sizes cannot see a
/// reordered enum, so [`source_fields`](abi::source_fields) carries a
/// hash of each crate whose types cross, taken by this crate's build
/// script. Any edit to those crates refuses every later library until
/// the window restarts, and the refusal says so; `fulgurite-widgets`
/// is not hashed, because no widget type crosses.
///
/// It cannot see everything: transitive dependency versions are not in
/// it (`docs/step4-hot-reload.md`, the stamp), a `#[global_allocator]`
/// in the library is invisible to it, and a hot library must not set one, because values
/// allocated on one side are freed on the other. **Nor may the loader**
/// (M102/T102.5, R-g-robust-5): every owned value a `Session` method
/// returns is allocated in the library and freed in the loader, so both
/// images must use `std::alloc::System`. The session's own handle does
/// not cross since then (`hot::Hot`); its returns still do.
pub mod abi {
    /// This image's stamp: the compiler, the target, the panic strategy,
    /// the framework's source, the core's build ([`fulgurite::reload::build_fields`]), and
    /// whatever the caller adds for the crates above the core.
    pub fn stamp(extra: &[(&'static str, String)]) -> String {
        let mut out = String::new();
        let mut put = |k: &str, v: &str| {
            out.push_str(k);
            out.push('=');
            out.push_str(v);
            out.push('\n');
        };
        put("rustc", env!("FULGURITE_RUSTC"));
        put("target", env!("FULGURITE_TARGET"));
        put("panic", if cfg!(panic = "unwind") { "unwind" } else { "abort" });
        // A crate may lay a type out differently under debug assertions,
        // and a window's loader and its library are two cargo invocations
        // that could be given two profiles.
        put("debug_assertions", if cfg!(debug_assertions) { "on" } else { "off" });
        // **The source, not only the sizes** (M49/T49.1, R4-F5): a
        // reordered enum keeps every size below and changes every tag.
        // `build.rs` hashes each crate whose types cross, the lockfile
        // that pins their dependencies, and the rustflags.
        for (k, v) in source_fields() {
            put(k, v);
        }
        for (k, v) in fulgurite::reload::build_fields() {
            put(k, &v);
        }
        for (k, v) in extra {
            put(k, v);
        }
        out
    }

    /// The source half of the stamp: one line per crate whose types
    /// cross, then the lockfile and the rustflags (see `build.rs` and
    /// `stamp_source.rs`). `fulgurite-widgets` is not here: no widget type
    /// crosses.
    ///
    /// **Only in this repository's layout** (M99/T99.19, R-n-reload-4):
    /// a sibling crate or lockfile the build script cannot find reads
    /// `unhashed`, with a `cargo:warning`, and then an edit to it does not
    /// refuse a library built before it (`docs/step4-hot-reload.md`, the
    /// stamp).
    pub fn source_fields() -> [(&'static str, &'static str); 5] {
        [
            ("source fulgurite", env!("FULGURITE_SRC_CORE")),
            ("source fulgurite-shell", env!("FULGURITE_SRC_SHELL")),
            ("source fulgurite-reload", env!("FULGURITE_SRC_RELOAD")),
            ("source Cargo.lock", env!("FULGURITE_SRC_LOCK")),
            ("rustflags", env!("FULGURITE_RUSTFLAGS")),
        ]
    }

    /// Why a library was refused: the first field whose value differs,
    /// or that one side has and the other does not.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Mismatch {
        pub field: String,
        pub loader: Option<String>,
        pub library: Option<String>,
    }

    impl core::fmt::Display for Mismatch {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            let show = |v: &Option<String>| v.clone().unwrap_or_else(|| "(absent)".into());
            // The source moved under a running window: nothing is wrong
            // with the library, but the loader still runs the old
            // framework, and only a restart changes that.
            if let Some(what) = self.field.strip_prefix("source ") {
                return write!(
                    f,
                    "the framework was edited since this window started: `{what}` hashes `{}` here and `{}` \
                     in the library; restart the window to pick up the edit",
                    show(&self.loader),
                    show(&self.library)
                );
            }
            write!(
                f,
                "the library was built differently: `{}` is `{}` here and `{}` in the library",
                self.field,
                show(&self.loader),
                show(&self.library)
            )
        }
    }

    /// Compare the loader's stamp with a library's, field by field in the
    /// loader's order, then any field only the library has.
    pub fn check(loader: &str, library: &str) -> Result<(), Mismatch> {
        // line-break: a stamp is `key=value` lines the framework writes itself (`stamp`), never a user's text.
        let parse = |s: &str| -> Vec<(String, String)> {
            s.lines()
                .filter_map(|l| l.split_once('='))
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        };
        let (a, b) = (parse(loader), parse(library));
        let get = |v: &[(String, String)], k: &str| v.iter().find(|(x, _)| x == k).map(|(_, y)| y.clone());
        for (k, v) in &a {
            let theirs = get(&b, k);
            if theirs.as_deref() != Some(v.as_str()) {
                return Err(Mismatch { field: k.clone(), loader: Some(v.clone()), library: theirs });
            }
        }
        for (k, v) in &b {
            if get(&a, k).is_none() {
                return Err(Mismatch { field: k.clone(), loader: None, library: Some(v.clone()) });
            }
        }
        Ok(())
    }

    /// Read a loaded library's stamp through its `fulgurite_abi_stamp`.
    /// `Err` as [`crate::raw::read`] refuses: a size over
    /// [`crate::raw::READ_CAP`], for which nothing is allocated, or an
    /// answer that never settled.
    ///
    /// # Safety
    /// `f` must be a library's `fulgurite_abi_stamp` export.
    pub unsafe fn read(f: unsafe extern "C" fn(*mut u8, usize) -> usize) -> Result<String, crate::raw::ReadError> {
        // SAFETY: as the caller vouches.
        unsafe { crate::raw::read(f) }.map(|b| String::from_utf8_lossy(&b).into_owned())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_first_differing_field_is_named_and_an_identical_stamp_passes() {
            let here = stamp(&[("extra", "1".into())]);
            assert_eq!(check(&here, &here), Ok(()), "an identical build must be accepted");
            let other = here.replace("\nextra=1", "\nextra=2");
            let m = check(&here, &other).unwrap_err();
            assert_eq!(m.field, "extra");
            let missing = here.replace("extra=1\n", "");
            assert_eq!(check(&here, &missing).unwrap_err().library, None);
            let more = format!("{here}new=1\n");
            assert_eq!(check(&here, &more).unwrap_err().field, "new");
        }

        /// §5's risk, checked: a type that crosses must be defined in a
        /// crate `build.rs` hashes, or it could change under a stamp that
        /// did not. Prints each type's path beside the crates allowed.
        #[test]
        fn every_crossing_type_is_defined_in_a_hashed_crate() {
            let hashed: Vec<String> = source_fields()
                .iter()
                .filter_map(|(k, _)| k.strip_prefix("source fulgurite"))
                .map(|rest| format!("fulgurite{}::", rest.replace('-', "_")))
                .collect();
            let paths = fulgurite::reload::crossing_types().into_iter().map(|c| c.path.to_string());
            #[cfg(feature = "window")]
            let paths = paths.chain([core::any::type_name::<Box<dyn fulgurite_shell::session::Session>>().to_string()]);
            let paths: Vec<String> = paths.collect();
            println!("hashed crates: {hashed:?}");
            for p in &paths {
                let ok = hashed.iter().any(|h| p.contains(h.as_str()));
                println!("  {p}: {}", if ok { "hashed" } else { "NOT HASHED" });
                assert!(ok, "`{p}` crosses the boundary from a crate the stamp does not hash");
            }
            assert!(paths.len() >= 6, "the list of crossing types is shorter than the stamp's: {}", paths.len());
        }

        /// The types the session seam names, read from the source of its
        /// three traits (`Session`, `FrameSource`, `Screen`) and of the
        /// structs `session.rs` defines for it (M91/T91.40, R-reload-2).
        /// Each entry is a textual path as written, from a `fn` line or a
        /// field line; doc comments and attributes are skipped.
        #[cfg(feature = "window")]
        fn seam_paths(src: &str) -> Vec<(String, String)> {
            const BLOCKS: [&str; 5] = [
                "pub trait Session: FrameSource {",
                "pub trait FrameSource {",
                "pub trait Screen {",
                "pub struct A11yTree {",
                "pub struct FrameTimes {",
            ];
            let mut out = Vec::new();
            for head in BLOCKS {
                let start = src.find(head).unwrap_or_else(|| panic!("session.rs has no `{head}`"));
                let body = &src[start + head.len()..];
                let body = &body[..body.find("\n}").expect("a closing brace")];
                for line in body.lines().map(str::trim) {
                    if line.starts_with("//") || line.starts_with("#[") || line.is_empty() {
                        continue;
                    }
                    let tokens = line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'));
                    for t in tokens.map(|t| t.trim_matches(':')).filter(|t| !t.is_empty()) {
                        out.push((head.to_string(), t.to_string()));
                    }
                }
            }
            out
        }

        /// The external crates a hashed crate's manifest names under
        /// `[dependencies]` — those `build.rs` hashes by locked version.
        #[cfg(feature = "window")]
        fn direct_external(manifest: &str) -> Vec<String> {
            let mut out = Vec::new();
            let mut on = false;
            for line in manifest.lines().map(str::trim) {
                if line.starts_with('[') {
                    on = line == "[dependencies]";
                    continue;
                }
                let Some((name, rest)) = line.split_once('=') else { continue };
                if on && !rest.contains("path =") && !name.trim().is_empty() && !name.starts_with('#') {
                    out.push(name.trim().replace('-', "_"));
                }
            }
            out
        }

        /// **M91/T91.40 (R-reload-2): every type the session seam names is
        /// classified, from the seam's own source.**
        /// `every_crossing_type_is_defined_in_a_hashed_crate` checks a
        /// hand-kept list of seven outer paths, so a type the seam gained
        /// was unchecked until someone listed it, and it could not see
        /// inside one: `A11yTree` is defined in the shell (hashed) and
        /// holds accesskit's `TreeUpdate`, a third-party type, which the
        /// stamp's "no crossing type holds a third-party type" denied.
        ///
        /// Three checks, each printed: every capitalised type a signature
        /// or a seam struct's field names has an entry below; each entry's
        /// defining path (`core::any::type_name`) is a hashed crate's or
        /// the standard library's; and every path that goes through an
        /// external crate a hashed crate depends on is declared, with that
        /// crate a direct dependency, whose locked version the stamp
        /// hashes (`build.rs`).
        #[cfg(feature = "window")]
        #[test]
        fn every_type_the_session_seam_names_is_classified() {
            use core::any::type_name;
            const SESSION: &str = include_str!("../../fulgurite-shell/src/session.rs");
            let mut external = direct_external(include_str!("../../fulgurite/Cargo.toml"));
            external.extend(direct_external(include_str!("../../fulgurite-shell/Cargo.toml")));
            let seam: &[(&str, &str)] = &[
                ("A11yTree", type_name::<fulgurite_shell::session::A11yTree>()),
                ("Action", type_name::<fulgurite::Action>()),
                ("Answer", type_name::<fulgurite::request::Answer<'static>>()),
                ("Arc", "alloc::sync::Arc"),
                ("Color", type_name::<fulgurite::Color>()),
                ("Composition", type_name::<fulgurite::event::Composition<'static>>()),
                // M92/T92.68: `Session::title`, borrowed when constant.
                ("Cow", "alloc::borrow::Cow"),
                ("Cursor", type_name::<fulgurite::style::Cursor>()),
                ("Damage", type_name::<fulgurite::retain::Damage>()),
                ("DisplayList", type_name::<fulgurite::DisplayList>()),
                ("Event", type_name::<fulgurite::Event>()),
                // M92/T92.10 (docs/seams-decision.md §4): the font seam.
                // The source crosses out by value: its parts (`Primary`,
                // `Fallbacks`, `FaceRef`) are shell types holding `Arc<str>`
                // and `FaceBuffer` (an `Arc` of a boxed slice since M102/T102.6)
                // and nothing of a font library. The fonts
                // object crosses in behind a shell trait; the stack behind it
                // is the loader's and is never named by the library.
                ("FontSource", type_name::<fulgurite_shell::fonts::FontSource>()),
                ("Fonts", type_name::<dyn fulgurite_shell::fonts::Fonts>()),
                ("FrameSource", type_name::<dyn fulgurite_shell::session::FrameSource>()),
                ("FrameTimes", type_name::<fulgurite_shell::session::FrameTimes>()),
                // M92/T92.54: `Session::lifecycle`'s argument, a shell enum.
                ("Lifecycle", type_name::<fulgurite_shell::program::Lifecycle>()),
                ("ImageSource", type_name::<dyn fulgurite::ImageSource>()),
                ("MenuMask", type_name::<fulgurite::menu::MenuMask>()),
                ("Option", "core::option::Option"),
                ("Outgoing", type_name::<fulgurite_shell::request::Outgoing>()),
                ("Reissued", type_name::<fulgurite_shell::Reissued>()),
                ("Screen", type_name::<dyn fulgurite_shell::session::Screen>()),
                ("ShaderTable", type_name::<fulgurite_shell::shader::ShaderTable<'static>>()),
                ("Shaping", type_name::<fulgurite_shell::fonts::Shaping>()),
                ("String", "alloc::string::String"),
                ("TrayModel", type_name::<fulgurite_shell::tray::TrayModel>()),
                ("Vec", "alloc::vec::Vec"),
                ("Waker", type_name::<dyn fulgurite::inbox::Waker>()),
            ];
            // A path through an external crate, declared: (path as written,
            // the crate, why it is sound).
            let third_party: &[(&str, &str, &str)] = &[(
                "fulgurite::observe::accesskit::TreeUpdate",
                "accesskit",
                "A11yTree's field under `a11y`; the core's direct dependency, so its locked version is in the \
                 stamp's lock hash, and `a11y` is in the stamp's feature fields",
            )];
            let hashed = ["fulgurite::", "fulgurite_shell::", "dyn fulgurite::", "dyn fulgurite_shell::"];
            let std = ["core::", "alloc::", "std::"];
            let mut failures = Vec::new();
            let paths = seam_paths(SESSION);
            let mut names: Vec<&str> = Vec::new();
            for (block, path) in &paths {
                let segs: Vec<&str> = path.split("::").collect();
                let last = *segs.last().unwrap();
                let declared = third_party.iter().any(|(p, _, _)| p == path);
                if last.chars().next().is_some_and(|c| c.is_ascii_uppercase()) && last != "Self" && !declared {
                    names.push(last);
                    if !seam.iter().any(|(n, _)| *n == last) {
                        failures.push(format!("`{path}` in `{block}` has no entry: classify it"));
                    }
                }
                if let Some(c) = segs.iter().find(|s| external.iter().any(|e| e == *s)) {
                    match third_party.iter().find(|(p, _, _)| p == path) {
                        Some((_, krate, why)) => println!("  third-party `{path}` ({krate}): {why}"),
                        None => failures.push(format!(
                            "`{path}` in `{block}` holds the external crate `{c}`, which no entry declares"
                        )),
                    }
                }
            }
            for (n, p) in seam {
                let ok = hashed.iter().chain(std.iter()).any(|h| p.starts_with(h));
                println!("  {n}: {p} ({})", if ok { "hashed or std" } else { "NOT HASHED" });
                if !ok {
                    failures.push(format!("`{n}` is defined at `{p}`, in a crate the stamp does not hash"));
                }
            }
            for (_, krate, _) in third_party {
                if !external.iter().any(|e| e == krate) {
                    failures.push(format!("`{krate}` is not a direct dependency of a hashed crate"));
                }
            }
            names.sort_unstable();
            names.dedup();
            println!(
                "the seam names {} types in {} paths; {} entries, {} declared third-party paths; external direct \
                 dependencies {external:?}",
                names.len(),
                paths.len(),
                seam.len(),
                third_party.len()
            );
            assert!(names.len() >= 20, "setup: the parser found only {} seam types: {names:?}", names.len());
            assert!(failures.is_empty(), "the session seam is not classified:\n{}", failures.join("\n"));
        }

        /// The gate above sees a method added to the seam: a signature
        /// naming a type it has no entry for, and one going through an
        /// external crate, are both reported. Run on the parser alone,
        /// over a copy of the trait with one line added.
        #[cfg(feature = "window")]
        #[test]
        fn the_seam_parser_sees_a_method_added() {
            let src = include_str!("../../fulgurite-shell/src/session.rs").replace(
                "pub trait Screen {",
                "pub trait Screen {\n    fn probe(&self) -> serde_json::Value;\n    fn other(&self) -> Gizmo;",
            );
            let found: Vec<String> = seam_paths(&src).into_iter().map(|(_, p)| p).collect();
            println!("added: serde_json::Value {}, Gizmo {}", found.iter().any(|p| p == "serde_json::Value"), found.iter().any(|p| p == "Gizmo"));
            assert!(found.iter().any(|p| p == "serde_json::Value") && found.iter().any(|p| p == "Gizmo"));
        }

        #[test]
        fn a_source_edit_names_the_crate_and_says_to_restart() {
            let here = stamp(&[]);
            let (k, v) = source_fields()[0];
            let edited = here.replace(&format!("{k}={v}"), &format!("{k}=0"));
            let m = check(&here, &edited).unwrap_err();
            let shown = m.to_string();
            println!("{shown}");
            assert_eq!(m.field, "source fulgurite");
            assert!(shown.contains("`fulgurite`") && shown.contains("restart"), "{shown}");
        }
    }
}

/// Export this image's ABI stamp as `fulgurite_abi_stamp` (M37/T37.0). The
/// argument is the extra fields, as for [`abi::stamp`].
#[macro_export]
macro_rules! export_abi_stamp {
    () => {
        $crate::export_abi_stamp!(&[]);
    };
    ($extra:expr) => {
        /// This library's ABI stamp. Two-call protocol.
        ///
        /// # Safety
        /// `(buf, cap)` must be a valid writable range or `(null, 0)`.
        #[no_mangle]
        pub unsafe extern "C" fn fulgurite_abi_stamp(buf: *mut u8, cap: usize) -> usize {
            let s = $crate::abi::stamp($extra);
            unsafe { $crate::raw::copy_out(s.as_bytes(), buf, cap) }
        }
    };
}

/// **A window's hot library, from both sides** — M37/T37.1
/// (`docs/plan-window-reload.md`).
///
/// The library side is [`boot`](hot::boot) (in the shell since M89/T89.7,
/// re-exported here), which [`export_program!`]
/// calls: the library's own `program()` is booted and the saved state
/// restored onto it, so a swap re-runs the **new** build's construction
/// (§2.2) and never goes through a pointer held from the old one — rule
/// 1, and M28/T28.7's defect in a new place.
///
/// The loader side is [`Build`](hot::Build): open a library, refuse it
/// unless its ABI stamp matches this image's, and boot sessions from it.
/// A session is borrowed in place rather than copied
/// (`docs/step4-hot-reload.md`, T37.0), which is what the stamp is for.
/// **No accepted library is ever unloaded** (§2.5): each `Build` leaks
/// its handle. One the stamp check refuses is closed (M94/T94.24,
/// R-h-close-48).
#[cfg(feature = "window")]
pub mod hot {
    use std::ffi::c_void;
    use std::path::{Path, PathBuf};

    use fulgurite::reload::symbols;
    use fulgurite_shell::session::{abi_fields, FrameSource, Screen, Session};

    /// This image's ABI stamp, with the shell's fields: what a window
    /// library exports and what its loader compares against.
    pub fn stamp() -> String {
        crate::abi::stamp(&abi_fields())
    }

    /// **Moved into the shell by M89/T89.7** (`docs/plan-windows.md`, hot
    /// reload): `OpenProgram::hot` boots a window program from a library,
    /// and the shell cannot depend on this crate. Re-exported here so every
    /// caller — `export_program!`, the window, the fixtures — keeps its path.
    pub use fulgurite_shell::session::hot::{boot, save, RESERVED};

    /// `fulgurite_boot(index, saved, len)` — indexed since M89/T89.7: 0 is the
    /// library's `program()`, `n` its window table's entry `n`.
    type BootFn = unsafe extern "C" fn(u16, *const u8, usize) -> *mut c_void;
    type DropFn = unsafe extern "C" fn(*mut c_void);
    type TakeFn = unsafe extern "C" fn(*mut u8, usize) -> usize;

    /// Why a library was not opened.
    #[derive(Debug)]
    pub enum Refused {
        /// The dynamic loader could not open it.
        Load(String),
        /// It was built differently (the stamp names how).
        Stamp(crate::abi::Mismatch),
        /// It does not export an entry point a window library must.
        Missing(&'static str),
        /// Its stamp could not be read: a size over
        /// [`crate::raw::READ_CAP`], refused before anything is allocated
        /// (M92/T92.96), or an answer that grew on every call
        /// (M94/T94.21).
        Unread(crate::raw::ReadError),
    }

    impl core::fmt::Display for Refused {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            match self {
                Refused::Load(e) => write!(f, "could not load the library: {e}"),
                Refused::Stamp(m) => write!(f, "{m}"),
                Refused::Missing(s) => write!(f, "the library exports no `{s}` — is it built with `export_program!`?"),
                Refused::Unread(crate::raw::ReadError::Oversized(n)) => {
                    write!(f, "the library's stamp is {n} B, over the {} B cap: not built by `export_program!`", crate::raw::READ_CAP)
                }
                Refused::Unread(crate::raw::ReadError::Unsettled(n)) => {
                    write!(f, "the library's stamp changed size on every read (last {n} B): not built by `export_program!`")
                }
            }
        }
    }

    /// One loaded build of a window library. Leaked, never unloaded; a
    /// library [`Build::open`] refused is closed.
    #[derive(Debug)]
    pub struct Build {
        path: PathBuf,
        boot: BootFn,
        drop: DropFn,
        take_panic: TakeFn,
    }

    /// A symbol's address, which stays valid for as long as `lib` stays
    /// loaded: once [`Build::open`] accepts it, for the process's life.
    fn sym<T: Copy>(lib: &libloading::Library, name: &'static [u8]) -> Result<T, Refused> {
        let shown = core::str::from_utf8(name).unwrap_or("?");
        // SAFETY: `T` is the fn type `symbols` documents for `name`; the
        // stamp was checked before any symbol but the stamp's is read.
        unsafe { lib.get::<T>(name) }.map(|s| *s).map_err(|_| Refused::Missing(shown))
    }

    impl Build {
        /// Open `path`, and refuse it unless it was built as this image
        /// was. Nothing but the stamp is called before the check.
        ///
        /// **Leaked only once accepted** (M94/T94.24, R-h-close-48). A
        /// library refused here is closed: it was leaked before its stamp
        /// was read, so every refused build stayed mapped (about 420 KB of
        /// RSS each), and after an edit to a hashed framework crate every
        /// build is refused until the window restarts. Closing one meets
        /// §2.5's three conditions for unloading: no thread ran its code
        /// but this one, in a stamp call that returned; nothing of it is
        /// kept (the stamp is copied, the refusal's text is ours); and it
        /// installed no panic hook, which only a boot does. A build
        /// accepted here stays loaded whatever its boot does.
        pub fn open(path: &Path) -> Result<Build, Refused> {
            // SAFETY: loading runs the library's initialisers; a window
            // library is built from this workspace's code.
            let lib = unsafe { libloading::Library::new(path) }.map_err(|e| Refused::Load(e.to_string()))?;
            // Every `?` below drops `lib`, which closes it.
            let read: TakeFn = sym(&lib, symbols::ABI_STAMP)?;
            // SAFETY: `fulgurite_abi_stamp` writes at most `cap` bytes.
            let theirs = unsafe { crate::abi::read(read) }.map_err(Refused::Unread)?;
            crate::abi::check(&stamp(), &theirs).map_err(Refused::Stamp)?;
            let build = Build {
                path: path.to_path_buf(),
                boot: sym(&lib, symbols::BOOT)?,
                drop: sym(&lib, symbols::DROP_SESSION)?,
                take_panic: sym(&lib, symbols::TAKE_PANIC)?,
            };
            // Accepted: never unloaded (§2.5), so the three addresses
            // above stay valid.
            std::mem::forget(lib);
            Ok(build)
        }

        pub fn path(&self) -> &Path {
            &self.path
        }

        /// Boot this build's program `index` — 0 is its `program()`, `n`
        /// its window table's entry `n` (M89/T89.7) — with `saved` restored
        /// onto it. `Err` with the library's report if its boot panicked or
        /// it has no window program `index`.
        pub fn boot(&self, index: u16, saved: Option<&[u8]>) -> Result<Hot, String> {
            let (ptr, len) = saved.map_or((core::ptr::null(), 0), |b| (b.as_ptr(), b.len()));
            // SAFETY: `(ptr, len)` is a live slice or null; the library
            // copies what it needs before returning.
            let p = unsafe { (self.boot)(index, ptr, len) };
            if p.is_null() {
                return Err(self.take_panic().unwrap_or_else(|| "the library's boot returned nothing".into()));
            }
            // **Kept as the library gave it** (M102/T102.5, R-g-robust-5): a
            // non-null `fulgurite_boot` result is a thin pointer to a
            // `Box<dyn Session>` the library allocated, and the stamp says
            // both sides lay one out alike. Taking it into a box here and
            // unwrapping freed the library's outer box with this image's
            // allocator; `Hot` holds the pointer and hands the same one
            // back to `fulgurite_drop`.
            Ok(Hot { session: p, drop: self.drop })
        }

        /// The report of the last panic the library caught outside a
        /// session's own guard — in `boot` or a drop.
        pub fn take_panic(&self) -> Option<String> {
            // SAFETY: `hot_take_panic` writes at most `cap` bytes.
            match unsafe { crate::abi::read(self.take_panic) } {
                Ok(s) => (!s.is_empty()).then_some(s),
                Err(crate::raw::ReadError::Oversized(n)) => {
                    Some(format!("the library's panic report is {n} B, over the {} B cap, and was not read", crate::raw::READ_CAP))
                }
                Err(crate::raw::ReadError::Unsettled(n)) => {
                    Some(format!("the library's panic report grew on every read (last {n} B), and was not read"))
                }
            }
        }
    }

    /// What one build of the application's library produced.
    #[derive(Debug, Clone)]
    pub enum Outcome {
        /// The library, at cargo's output path.
        Built(PathBuf),
        /// The compiler's diagnostics. `output` is cargo's output path,
        /// which may still hold an **earlier** build — the reason a
        /// failed build must never be swapped to (T37.2's injection).
        Failed { log: String, output: PathBuf },
    }

    /// The application crate a window rebuilds as a library (§2.6):
    /// `cargo rustc -p <name> --lib --crate-type cdylib` into its own
    /// target directory, so the running binary's artifacts are left alone.
    #[derive(Debug, Clone)]
    pub struct Crate {
        pub manifest: PathBuf,
        /// The package's name, which `-p` takes.
        pub name: String,
        /// The library target's name, which names the file cargo writes:
        /// `[lib] name`, else the package's with `-` as `_`
        /// (M94/T94.24, R-h-close-45).
        pub lib: String,
        pub features: String,
        /// The cargo profile the library builds in, by its `--profile`
        /// name: `dev`, `release`, or one of the workspace's own, such as
        /// `hot` (M102/T102.16). It was a `release: bool` until the
        /// showcase's latency step, which a release build missed by three
        /// times (`docs/plan-reload-hardening.md` T49.12): a window built
        /// in `[profile.hot]` must rebuild its library in it too, since
        /// the ABI stamp refuses a library whose debug assertions differ.
        pub profile: String,
        pub target_dir: PathBuf,
    }

    /// The directory under a target directory that cargo writes profile
    /// `profile`'s artifacts to: `debug` for `dev` and `test`, `release`
    /// for `release` and `bench`, and a custom profile's own name.
    pub fn profile_dir(profile: &str) -> &str {
        match profile {
            "dev" | "test" => "debug",
            "release" | "bench" => "release",
            other => other,
        }
    }

    /// `[package] name` and `[lib] name` from a manifest's text — the
    /// two keys `Crate::at` needs, in every form TOML writes a one-line
    /// string: a basic string with its escapes, a literal string, a
    /// trailing comment, spaces in a table header, and a header for an
    /// array of tables (`[[bin]]`) ending the table before it. A table
    /// header that never closes is refused, naming its line. An inline
    /// table (`package = { name = .. }`) or a dotted key
    /// (`package.name = ..`) is not read: neither is how cargo writes a
    /// manifest, and both answer "no `[package]` name" rather than a wrong
    /// name.
    pub fn manifest_names(text: &str) -> Result<(Option<String>, Option<String>), String> {
        let (mut package, mut lib) = (None, None);
        let mut table = String::new();
        // line-break: TOML's newline is LF or CRLF alone, which is `str::lines`' set; a U+2028 in a manifest is not a line there.
        for (i, raw) in text.lines().enumerate() {
            let l = raw.trim();
            if l.starts_with('[') {
                let array = l.starts_with("[[");
                let inner = l.trim_start_matches('[');
                let Some(end) = inner.find(']') else {
                    return Err(format!("line {}: a table header that never closes: `{l}`", i + 1));
                };
                table = if array { String::new() } else { inner[..end].trim().to_string() };
                continue;
            }
            let Some((k, v)) = l.split_once('=') else { continue };
            if !matches!(k.trim(), "name" | "\"name\"" | "'name'") {
                continue;
            }
            let Some(value) = one_line_string(v.trim()) else { continue };
            match table.as_str() {
                "package" => package = package.or(Some(value)),
                "lib" => lib = lib.or(Some(value)),
                _ => {}
            }
        }
        Ok((package, lib))
    }

    /// A TOML one-line string at the start of `v`, followed by nothing
    /// or a comment: `"..."` with its escapes, or `'...'` as written.
    fn one_line_string(v: &str) -> Option<String> {
        let (value, rest) = if let Some(r) = v.strip_prefix('\'') {
            let (s, rest) = r.split_once('\'')?;
            (s.to_string(), rest)
        } else {
            let mut chars = v.strip_prefix('"')?.char_indices();
            let mut out = String::new();
            let end = loop {
                let (i, c) = chars.next()?;
                match c {
                    '"' => break i + 2,
                    '\\' => out.push(match chars.next()?.1 {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        c => c,
                    }),
                    c => out.push(c),
                }
            };
            (out, &v[end..])
        };
        let rest = rest.trim_start();
        (rest.is_empty() || rest.starts_with('#')).then_some(value)
    }

    impl Crate {
        /// The package at `dir`: its `Cargo.toml`'s `[package] name`, and
        /// its `[lib] name` if it renames the library.
        ///
        /// **Read as TOML writes the two keys** (M94/T94.24,
        /// R-h-close-45). It took the first `name =` line after
        /// `[package]` and stripped only `"`, so a literal string
        /// (`'app'`) or a trailing comment reached cargo as a package name
        /// it refused, and every build failed; and the library was named
        /// after the package, so a renamed `[lib]` built and was answered
        /// `Built` for a file cargo never wrote. [`manifest_names`] reads
        /// both kinds of string, escapes and comments; it is not a whole
        /// TOML parser, because the `toml` crate as a dependency of this
        /// crate moved its ABI stamp's lock hash (plan §6, R-h-close-45).
        pub fn at(dir: &Path, features: &str, profile: &str, target_dir: PathBuf) -> Result<Crate, String> {
            let manifest = dir.join("Cargo.toml");
            let text = std::fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
            let (name, lib) = manifest_names(&text).map_err(|e| format!("{}: {e}", manifest.display()))?;
            let name = name.ok_or_else(|| format!("{}: no [package] name", manifest.display()))?;
            let lib = lib.unwrap_or_else(|| name.replace('-', "_"));
            Ok(Crate { manifest, name, lib, features: features.to_string(), profile: profile.to_string(), target_dir })
        }

        /// Where cargo writes the library: under [`profile_dir`] of the
        /// crate's profile.
        pub fn output(&self) -> PathBuf {
            let lib = format!("{}{}{}", std::env::consts::DLL_PREFIX, self.lib, std::env::consts::DLL_SUFFIX);
            self.target_dir.join(profile_dir(&self.profile)).join(lib)
        }

        /// Build it once, synchronously. The diagnostics are cargo's
        /// stderr, in `--message-format short`.
        pub fn build(&self) -> Outcome {
            let mut cmd = std::process::Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
            cmd.arg("rustc")
                .arg("--manifest-path")
                .arg(&self.manifest)
                .args(["-p", &self.name, "--lib", "--crate-type", "cdylib", "--message-format", "short"])
                .arg("--target-dir")
                .arg(&self.target_dir)
                .args(["--profile", &self.profile]);
            if !self.features.is_empty() {
                cmd.args(["--features", &self.features]);
            }
            match cmd.output() {
                // **`Built` names a file that is there** (R-h-close-45): a
                // library cargo did not write where it was looked for is
                // a failure the error bar can explain.
                Ok(o) if o.status.success() && !self.output().is_file() => Outcome::Failed {
                    log: format!(
                        "cargo built `{}`, but wrote no library at {}: is its `[lib]` a `cdylib`-capable library target?",
                        self.name,
                        self.output().display()
                    ),
                    output: self.output(),
                },
                Ok(o) if o.status.success() => Outcome::Built(self.output()),
                Ok(o) => Outcome::Failed { log: String::from_utf8_lossy(&o.stderr).into_owned(), output: self.output() },
                Err(e) => Outcome::Failed { log: format!("could not run cargo: {e}"), output: self.output() },
            }
        }
    }

    /// **When a window swaps, and to what** — M37/T37.2 (§2.6, rule 2).
    ///
    /// A build's outcome arrives from the builder thread, [staged](stage)
    /// there (its library read, hashed and copied); the swap happens
    /// later, **between frames**, when the window calls [`Reloader::swap`].
    /// A failed build, a refused library and a boot that panicked all
    /// leave the running session in place and say why in [`error`].
    ///
    /// [`error`]: Reloader::error
    #[derive(Debug, Default)]
    pub struct Reloader {
        /// The content hash of the library **running**, so a build that
        /// changed nothing does not swap. Set by a successful swap, not by
        /// queueing one: a library that was refused or panicked while
        /// booting is retried when it is built again.
        hash: Option<u64>,
        pending: Option<(PathBuf, u64)>,
        /// **The build running** — the one the last successful swap put in
        /// — kept so a window opened after it boots from it
        /// ([`Reloader::open`], M89/T89.7). `None` until the first swap.
        build: Option<Build>,
        /// Why the last build or swap did not take: the compiler's log, a
        /// stamp refusal, a boot's panic. Cleared by a successful swap,
        /// **unless the failure came after the build it swapped in**
        /// (M94/T94.24, R-h-close-47): then the newest source still does
        /// not compile, and the bar stays until a later build succeeds.
        pub error: Option<String>,
        /// The error was set after `pending` was queued, so swapping
        /// `pending` in does not answer it (R-h-close-47).
        error_after_pending: bool,
        /// What the last swap **did** take but could not keep all of: one
        /// line per kept field whose type no longer fits, which holds its
        /// boot value (§2.4 — nothing is refused, because refusing would
        /// trap the user on the old code). Replaced by the next swap.
        pub warning: Option<String>,
        /// Swaps completed.
        pub reloads: u32,
        /// Whether the last swap **changed the tree's shape** — M49/T49.11
        /// (R4-F7). A node's identity is its table offset, so an agent
        /// holding node indices must resolve them again; the author id and
        /// a `#a > #b` path survive. `false` for an edit that kept the shape.
        pub shape_changed: bool,
        /// What the last swap did with the old build's **work in flight**
        /// — M49/T49.10 (R4-F3): how many jobs the new build re-issued
        /// through its own `job_for`, and how many it had no job for.
        /// Not a [`warning`](Reloader::warning): a re-issue resets nothing,
        /// and the warning is a bar held over the window until the next
        /// swap. `app.reloads` reports it and the window logs it.
        pub reissued: fulgurite_shell::Reissued,
        /// A build is running.
        pub building: bool,
        /// The copies the last two successful swaps put in, oldest first —
        /// M91/T91.40 (R-reload-4). Every other copy is unlinked when it
        /// stops being one of these (see [`Reloader::outcome`]).
        kept: Vec<PathBuf>,
    }

    /// **Unlink a copy this `Reloader` wrote** — M91/T91.40 (R-reload-4).
    ///
    /// Every accepted build is copied to a path of its own and every
    /// library stays loaded (§2.5), and until T91.40 nothing deleted a
    /// copy, so `target/reload/` grew by one cdylib per swap for as long
    /// as a window ran. **Unlinking a mapped library is safe on Linux**
    /// and on macOS: the mapping holds the inode, and the name is never
    /// reused, because copy numbers are process-wide (`COPIES`). Windows
    /// refuses to delete a loaded DLL; there the removal fails and the
    /// copy stays, which is the behaviour before T91.40 and costs only
    /// disk. A failure is therefore ignored.
    ///
    /// **Only this process's copies are named so** (M94/T94.24,
    /// R-h-close-44): a copy's name carries the process id beside its
    /// number, because every window process of one binary writes into the
    /// same `target/reload`, and with the number alone two of them wrote,
    /// and unlinked, each other's pending library.
    fn unlink(copy: &Path) {
        let _ = std::fs::remove_file(copy);
    }

    /// The copy number, **process-wide** — M88/T88.1. It was a field of
    /// each `Reloader`, so a second `Reloader` in one process numbered its
    /// first copy `-hot-1` again and `std::fs::write` truncated a library
    /// the loader still had mapped: the next symbol lookup through that
    /// image read a rewritten page and the process died with `SIGSEGV`
    /// inside `dlsym`. `fixtures/reload-host` found it, the first loader
    /// to swap the same library with two `Reloader`s
    /// (`docs/plan-platform-requests.md`, What building found).
    ///
    /// **Process-wide is not machine-wide** (M94/T94.24, R-h-close-44):
    /// a second window process of the same binary counts from `-hot-1`
    /// too, into the same directory, so the copy's name carries the
    /// process id as well ([`copy_name`]).
    static COPIES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

    /// The `n`th copy of `path` this process makes:
    /// `<stem>-hot-<pid>-<n>.<ext>`, unique across processes sharing a
    /// directory (R-h-close-44) as well as within one (`COPIES`).
    fn copy_name(path: &Path, n: u32) -> PathBuf {
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("lib");
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("so");
        path.with_file_name(format!("{stem}-hot-{}-{n}.{ext}", std::process::id()))
    }

    fn hash(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in bytes {
            h = (h ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }

    /// A build's [`Outcome`], made ready for [`Reloader::outcome`].
    #[derive(Debug, Clone)]
    pub enum Staged {
        /// The library, copied to a path of its own, and its content hash.
        Ready { copy: PathBuf, hash: u64 },
        /// The compiler's diagnostics.
        Failed { log: String },
        /// The build succeeded and its library could not be read or
        /// copied: why.
        Unusable { error: String },
    }

    /// **Read, hash and copy a build's library** — on the thread that
    /// built it, never the event loop's (M94/T94.24, R-h-close-46). The
    /// copy is the library at a path of its own (the dynamic loader
    /// caches by path, so reopening one name would hand back the old
    /// image), named for this process (`copy_name`); the hash is what
    /// [`Reloader::outcome`] compares with the library running. A build
    /// whose bytes are the running library's is copied too, and
    /// unlinked there: whether it changed is known only on the loop.
    pub fn stage(o: Outcome) -> Staged {
        let path = match o {
            Outcome::Built(path) => path,
            Outcome::Failed { log, .. } => return Staged::Failed { log },
        };
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => return Staged::Unusable { error: format!("{}: {e}", path.display()) },
        };
        let hash = hash(&bytes);
        let n = COPIES.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let copy = copy_name(&path, n);
        // **Written beside it and renamed over it**, never written in
        // place: a rename replaces the name and leaves an image another
        // process still has mapped intact, where a truncating write
        // rewrites its pages under it (the defect `COPIES` records).
        let mut tmp = copy.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        if let Err(e) = std::fs::write(&tmp, &bytes).and_then(|()| std::fs::rename(&tmp, &copy)) {
            let _ = std::fs::remove_file(&tmp);
            return Staged::Unusable { error: format!("{}: {e}", copy.display()) };
        }
        Staged::Ready { copy, hash }
    }

    impl Reloader {
        pub fn new() -> Self {
            Self::default()
        }

        /// A library waiting for the next frame boundary.
        pub fn pending(&self) -> Option<&Path> {
            self.pending.as_ref().map(|(p, _)| p.as_path())
        }

        /// Take a build's outcome, [staged](stage) off this thread. A
        /// success whose bytes differ from the running library waits for
        /// [`Reloader::swap`] at its copy; one whose bytes are the running
        /// library's is unlinked, and clears an earlier failure.
        ///
        /// **Nothing here reads, hashes or copies the library**
        /// (M94/T94.24, R-h-close-46): a window calls this on its event
        /// loop, and [`stage`] did all three there, about 360 ms frozen per
        /// build of a 131 MB debug cdylib. The work left is bookkeeping and
        /// an unlink.
        pub fn outcome(&mut self, o: Staged) {
            self.building = false;
            match o {
                Staged::Ready { copy, hash } => {
                    if self.hash == Some(hash) {
                        // The build succeeded and is what is running: an
                        // earlier failure no longer describes anything —
                        // the ordinary case of fixing a typo back to the
                        // source that last built.
                        self.error = None;
                        unlink(&copy);
                        if let Some((old, _)) = self.pending.take() {
                            unlink(&old);
                        }
                        return;
                    }
                    // A copy that was waiting and never swapped in is
                    // superseded, and never opened: unlinked (T91.40).
                    if let Some((old, _)) = self.pending.replace((copy, hash)) {
                        unlink(&old);
                    }
                    // Newer than any failure so far: its swap answers it.
                    self.error_after_pending = false;
                }
                Staged::Failed { log: error } | Staged::Unusable { error } => {
                    self.error = Some(error);
                    // A build waiting to swap is older than this failure,
                    // so its swap must not clear it (R-h-close-47).
                    self.error_after_pending = self.pending.is_some();
                }
            }
        }

        /// **A session for window program `index` from the build running**
        /// — M89/T89.7 (`docs/plan-windows.md`, hot reload). `None` before
        /// the first swap: the window's own static table serves until then,
        /// through `OpenProgram::hot(None)`. `Some(Err)` with the library's
        /// report when its boot panicked or it has no such entry.
        ///
        /// A window opened after a swap is therefore the **new** build's
        /// program — never one held from the build the window started with
        /// (`docs/events-decision.md` rule 3).
        pub fn open(&self, index: u16) -> Option<Result<Box<dyn Session>, String>> {
            let build = self.build.as_ref()?;
            Some(build.boot(index, None).map(|h| Box::new(h) as Box<dyn Session>))
        }

        /// **At a frame boundary, one session** — the program's own (index
        /// 0): [`Reloader::swap_all`] over `current` alone, for a loader with
        /// one session (`fixtures/reload-host`). `adopt` sets the new one up
        /// (waker and window state). Whether it changed.
        pub fn swap(&mut self, current: &mut Box<dyn Session>, adopt: impl FnOnce(&mut dyn Session)) -> bool {
            let mut adopt = Some(adopt);
            self.swap_all(&mut [(0, current)], |_, s| {
                if let Some(a) = adopt.take() {
                    a(s)
                }
            })
        }

        /// **At a frame boundary, every session at once** — M89/T89.7. If a
        /// library is waiting, open it and boot **each** of `sessions` —
        /// `(program index, session)`, the windowless session and every
        /// window's — from it with that session's saved state, **before any
        /// is replaced**. One refusal, a stamp or a boot that panicked,
        /// leaves them all on the build they run (rule 2) **and starts
        /// nothing** (M91/T91.40): no carried work, and since M99/T99.15
        /// (R-n-reload-1) no job a new boot returned, since a boot with
        /// saved state installs no spawner. Otherwise each new session's
        /// spawner is installed and its boot's jobs and carried work in
        /// flight are started (`Session::start_carried`),
        /// `adopt(i, new)` sets each up (its own waker and window state) and
        /// every one is replaced. Whether they changed.
        ///
        /// The shape change and re-issue reported are the first session's
        /// (the primary, or a daemon's windowless one); the restore logs of
        /// all are joined into [`warning`](Reloader::warning). Both
        /// libraries stay loaded either way (§2.5).
        pub fn swap_all(
            &mut self,
            sessions: &mut [(u16, &mut Box<dyn Session>)],
            mut adopt: impl FnMut(usize, &mut dyn Session),
        ) -> bool {
            let Some((path, h)) = self.pending.take() else { return false };
            let build = match Build::open(&path) {
                Ok(b) => b,
                Err(e) => {
                    self.error = Some(format!("{}: {e}", path.display()));
                    // Refused: it will never be opened again, since the
                    // next build is a new copy (T91.40).
                    unlink(&path);
                    return false;
                }
            };
            let shape = sessions.first().map(|(_, s)| s.shape());
            let mut next: Vec<Box<dyn Session>> = Vec::with_capacity(sessions.len());
            for (index, current) in sessions.iter() {
                let saved = current.save();
                match build.boot(*index, Some(&saved)) {
                    Ok(hot) => next.push(Box::new(hot)),
                    Err(report) => {
                        // Every session booted so far is dropped here, back
                        // into the new library; none was put in place.
                        self.error = Some(if *index == 0 {
                            format!("the new build panicked while booting: {report}")
                        } else {
                            format!("the new build panicked while booting window program {index}: {report}")
                        });
                        // Refused, and mapped: unlinked (T91.40).
                        unlink(&path);
                        return false;
                    }
                }
            }
            // **Every boot succeeded: only now is the work in flight
            // started** (M91/T91.40, R-reload-1), and each boot's own jobs
            // (M99/T99.15, R-n-reload-1). Each boot kept its
            // session's carried descriptors; started at the boot, a swap
            // refused by a later session ran the earlier ones' jobs into
            // sessions nobody kept.
            let mut logs = Vec::new();
            for (i, (mut s, (_, current))) in next.into_iter().zip(sessions.iter_mut()).enumerate() {
                s.start_carried();
                adopt(i, &mut *s);
                if i == 0 {
                    self.shape_changed = Some(s.shape()) != shape;
                    self.reissued = s.reissued();
                }
                let log = s.take_restore_log();
                if !log.is_empty() {
                    logs.push(log);
                }
                **current = s;
            }
            self.hash = Some(h);
            self.build = Some(build);
            // **Keep the running copy and the one before it** (T91.40):
            // copy N-2 is unlinked.
            self.kept.push(path);
            while self.kept.len() > 2 {
                unlink(&self.kept.remove(0));
            }
            self.reloads += 1;
            // A failure after this build was queued still describes the
            // newest source (R-h-close-47); any other is answered.
            if !std::mem::take(&mut self.error_after_pending) {
                self.error = None;
            }
            self.warning = (!logs.is_empty()).then(|| logs.join("\n"));
            true
        }
    }

    /// **A `Reloader` unlinks the copies it still names when it goes**
    /// (M94/T94.24, R-h-close-44): its pending copy and the two it kept.
    /// Before copy names carried the process id, a restarted window
    /// numbered from `-hot-1` again and wrote over the last run's copies;
    /// now nothing would, so a window that exits without this leaves them
    /// in `target/reload`. The libraries stay mapped (§2.5), which is what
    /// `unlink` already relies on. A process that dies without dropping
    /// its `Reloader` still leaves its copies behind.
    impl Drop for Reloader {
        fn drop(&mut self) {
            if let Some((p, _)) = self.pending.take() {
                unlink(&p);
            }
            for p in self.kept.drain(..) {
                unlink(&p);
            }
        }
    }

    /// A session a library built, returned to that library to be dropped.
    ///
    /// **Its handle makes a round trip** — M102/T102.5 (R-g-robust-5):
    /// `session` is the pointer the library's `fulgurite_boot` returned (a
    /// thin pointer to the `Box<dyn Session>` it allocated), borrowed here
    /// and handed back, the same pointer, to `fulgurite_drop`. Before, the
    /// loader took the outer box (freeing the library's allocation with
    /// its own allocator) and gave a new one back (which the library then
    /// freed), so a loader and library on different allocators corrupted
    /// both heaps at the first boot. Values a `Session` method returns
    /// still cross: both images use `std::alloc::System` (this crate's
    /// note on the stamp, `abi`).
    pub struct Hot {
        session: *mut core::ffi::c_void,
        drop: DropFn,
    }

    impl Hot {
        fn s(&self) -> &dyn Session {
            // SAFETY: `session` is `fulgurite_boot`'s live, non-null
            // `give::<Box<dyn Session>>` until `drop` hands it back, and is
            // borrowed only through `&self`/`&mut self`.
            unsafe { crate::raw::get::<Box<dyn Session>>(self.session) }.expect("a live session").as_ref()
        }
        fn m(&mut self) -> &mut dyn Session {
            // SAFETY: as `s`, exclusively through `&mut self`.
            unsafe { crate::raw::get_mut::<Box<dyn Session>>(self.session) }.expect("a live session").as_mut()
        }
    }

    impl Drop for Hot {
        fn drop(&mut self) {
            let p = core::mem::replace(&mut self.session, core::ptr::null_mut());
            if !p.is_null() {
                // SAFETY: `p` is the pointer `Build::boot` got from this
                // library, handed back once.
                unsafe { (self.drop)(p) };
            }
        }
    }

    impl FrameSource for Hot {
        fn list(&self) -> &fulgurite::DisplayList {
            self.s().list()
        }
        fn take_damage_for_age(&mut self, age: u8) -> fulgurite::retain::Damage {
            self.m().take_damage_for_age(age)
        }
        fn timings(&self) -> (u64, u64) {
            self.s().timings()
        }
        /// The library's session's store, re-asked on every present and
        /// never held by the loader (M84/T84.6): a swapped-in build's
        /// assets reach the renderer through this forward.
        fn images(&self) -> Option<&dyn fulgurite::ImageSource> {
            self.s().images()
        }
    }

    impl Session for Hot {
        fn post(&mut self, ev: fulgurite::Event) {
            self.m().post(ev)
        }
        fn copy(&mut self) -> Option<String> {
            self.m().copy()
        }
        fn has_focus(&self) -> bool {
            self.s().has_focus()
        }
        fn focus(&self) -> Option<u32> {
            self.s().focus()
        }
        fn paste(&mut self, text: &str) -> Option<usize> {
            self.m().paste(text)
        }
        fn compose(&mut self, c: fulgurite::event::Composition<'_>) -> bool {
            self.m().compose(c)
        }
        fn caret_rect(&mut self) -> Option<[f32; 4]> {
            self.m().caret_rect()
        }
        fn set_scale(&mut self, scale: f32) {
            self.m().set_scale(scale)
        }
        fn scale(&self) -> f32 {
            self.s().scale()
        }
        fn to_logical(&self, x: f32, y: f32) -> (f32, f32) {
            self.s().to_logical(x, y)
        }
        fn resize(&mut self, width: u32, height: u32) {
            self.m().resize(width, height)
        }
        fn set_insets(&mut self, insets: [u32; 4]) {
            self.m().set_insets(insets)
        }
        fn lifecycle(&mut self, l: fulgurite_shell::program::Lifecycle) -> bool {
            self.m().lifecycle(l)
        }
        fn frame(&mut self, dt_ms: f32, width: u32, height: u32) -> bool {
            self.m().frame(dt_ms, width, height)
        }
        fn failed(&self) -> bool {
            self.s().failed()
        }
        fn retry(&mut self) -> bool {
            self.m().retry()
        }
        fn title(&self) -> std::borrow::Cow<'static, str> {
            self.s().title()
        }
        fn cursor(&mut self) -> fulgurite::style::Cursor {
            self.m().cursor()
        }
        fn next_deadline_ms(&mut self) -> Option<f32> {
            self.m().next_deadline_ms()
        }
        fn poll_ms(&mut self) -> Option<f32> {
            self.m().poll_ms()
        }
        fn poll(&mut self) -> bool {
            self.m().poll()
        }
        fn more_deferred(&self) -> bool {
            self.s().more_deferred()
        }
        fn set_waker(&mut self, waker: std::sync::Arc<dyn fulgurite::inbox::Waker>) {
            self.m().set_waker(waker)
        }
        fn page(&self) -> fulgurite::Color {
            self.s().page()
        }
        fn agent(&mut self, req: &str, screen: &mut dyn Screen) -> String {
            self.m().agent(req, screen)
        }
        fn agent_frame_done(&mut self, timing: fulgurite_shell::session::FrameTimes) {
            self.m().agent_frame_done(timing)
        }
        fn save(&self) -> Vec<u8> {
            self.s().save()
        }
        fn take_restore_log(&mut self) -> String {
            self.m().take_restore_log()
        }
        fn reissued(&self) -> fulgurite_shell::Reissued {
            self.s().reissued()
        }
        fn repaint_all(&mut self) {
            self.m().repaint_all()
        }
        fn damage(&self) -> fulgurite::retain::Damage {
            self.s().damage()
        }
        fn a11y_tree(&self) -> Option<fulgurite_shell::session::A11yTree> {
            self.s().a11y_tree()
        }
        fn a11y_action(&mut self, target: u64, action: fulgurite::Action) -> bool {
            self.m().a11y_action(target, action)
        }
        fn shape(&self) -> u64 {
            self.s().shape()
        }
        fn wants_quit(&self) -> bool {
            self.s().wants_quit()
        }
        // M92/T92.10: the font seam, both directions. The source is owned
        // data copied out of the library; the fonts object is the
        // loader's, lent in. `set_fonts` left unforwarded leaves the
        // library's session on block metrics under a renderer drawing
        // glyphs: `just hot-window-drive`'s `process.fonts` check.
        fn font_source(&self) -> fulgurite_shell::fonts::FontSource {
            self.s().font_source()
        }
        fn set_fonts(&mut self, fonts: Option<std::sync::Arc<dyn fulgurite_shell::fonts::Fonts>>) {
            self.m().set_fonts(fonts)
        }
        fn shaders(&self) -> fulgurite_shell::shader::ShaderTable<'_> {
            self.s().shaders()
        }
        // M88/T88.3: the request seam. A request is drained from, and its
        // answer applied to, the session loaded now.
        fn take_requests(&mut self) -> Vec<fulgurite_shell::request::Outgoing> {
            self.m().take_requests()
        }
        fn answer(&mut self, tag: u64, a: fulgurite::request::Answer<'_>) {
            self.m().answer(tag, a)
        }
        // M90/T90.6: the tray's seam. The model is owned data and the
        // mask is asked of the session loaded now, so a swap's new build
        // answers both.
        fn tray_model(&self) -> Option<fulgurite_shell::tray::TrayModel> {
            self.s().tray_model()
        }
        fn menu_state(&mut self) -> Option<fulgurite::menu::MenuMask> {
            self.m().menu_state()
        }
        fn start_carried(&mut self) {
            self.m().start_carried()
        }
        fn forget_held_keys(&mut self) {
            self.m().forget_held_keys()
        }
    }

    /// **A session's handle is freed by the side that made it** —
    /// M102/T102.5 (R-g-robust-5). [`Build::boot`] over stand-in entry
    /// points that run as the library (`crate::sided`): the library boots
    /// a real `Local` session and gives it, the loader holds and drops the
    /// `Hot`, and the library's `fulgurite_drop` takes it back. No block
    /// may be freed on the side that did not make it. Injection (recorded
    /// in the commit): today's handling, the outer box taken in `boot` and
    /// a new one given in `drop`.
    #[cfg(test)]
    mod round_trip {
        use super::{Build, Session};
        use crate::sided;
        use core::ffi::c_void;
        use core::sync::atomic::Ordering;
        use fulgurite::prelude::*;
        use fulgurite::Color;
        use fulgurite_shell::session::{Crashing, Local};
        use fulgurite_shell::Host;
        use fulgurite_widgets::prelude::*;

        #[derive(StaticTree, Default)]
        #[widget(column)]
        struct Ui {
            first: Label,
        }

        #[derive(DeriveApp, Default)]
        struct App {
            #[tree]
            ui: Ui,
        }

        unsafe extern "C" fn boot_as_library(_index: u16, _saved: *const u8, _len: usize) -> *mut c_void {
            let was = sided::set(sided::LIBRARY);
            let mut app = App::default();
            app.ui.first.set("first");
            let host: Host<App> = Host::new(app, 200, 100);
            let s: Box<dyn Session> = Box::new(Local::from_host(host, "round trip", Color(255, 255, 255, 255), Crashing));
            let p = crate::raw::give(s);
            sided::set(was);
            p
        }

        unsafe extern "C" fn drop_as_library(p: *mut c_void) {
            let was = sided::set(sided::LIBRARY);
            // SAFETY: `p` is `boot_as_library`'s, handed back once.
            drop(unsafe { crate::raw::take::<Box<dyn Session>>(p) });
            sided::set(was);
        }

        unsafe extern "C" fn no_panic(_buf: *mut u8, _cap: usize) -> usize {
            0
        }

        #[test]
        fn a_session_handle_is_freed_by_the_side_that_made_it() {
            let build = Build { path: std::path::PathBuf::new(), boot: boot_as_library, drop: drop_as_library, take_panic: no_panic };
            let (foreign, made) = (sided::FOREIGN.load(Ordering::SeqCst), sided::LIBRARY_ALLOCS.load(Ordering::SeqCst));
            let was = sided::set(sided::LOADER);
            // **No frame between**: a `Session` method runs the library's
            // code on the library's allocator, which a stand-in in this
            // image cannot model (a first draft framed here and counted
            // the frame's own frees as the loader's).
            let hot = build.boot(0, None).expect("the stand-in library boots");
            drop(hot);
            sided::set(was);
            let foreign = sided::FOREIGN.load(Ordering::SeqCst) - foreign;
            let made = sided::LIBRARY_ALLOCS.load(Ordering::SeqCst) - made;
            println!("boot, then drop: {made} blocks the library made; {foreign} freed on the other side (bound 0)");
            assert!(made > 0, "setup: the library side allocated nothing");
            assert_eq!(foreign, 0, "{foreign} blocks were freed by the side that did not make them");
        }
    }

    /// **`Hot` forwards what a window tells its session** — M92/T92.53,
    /// §1 rule 4 of `docs/plan-goal-fixes-d06e7bec.md`: a new `Session`
    /// method is required, and a wrapper that does not forward it is red
    /// here. A `Hot` over a session in this process (no library: `drop`
    /// takes the box back as `fulgurite_drop` would) is told the same as
    /// a bare session, and must draw the same frame.
    #[cfg(test)]
    mod forwards {
        use super::Hot;
        use fulgurite::prelude::*;
        use fulgurite::Color;
        use fulgurite_shell::session::{Crashing, Local, Session};
        use fulgurite_shell::Host;
        use fulgurite_widgets::prelude::*;

        #[derive(StaticTree, Default)]
        #[widget(column)]
        struct Ui {
            first: Label,
        }

        #[derive(DeriveApp, Default)]
        struct App {
            #[tree]
            ui: Ui,
        }

        unsafe extern "C" fn drop_here(p: *mut core::ffi::c_void) {
            // SAFETY: `p` is `give::<Box<dyn Session>>`'s, from `hot` below.
            drop(unsafe { crate::raw::take::<Box<dyn Session>>(p) });
        }

        fn local() -> Box<dyn Session> {
            let mut app = App::default();
            app.ui.first.set("first");
            let host: Host<App> = Host::new(app, 200, 100);
            Box::new(Local::from_host(host, "forwards", Color(255, 255, 255, 255), Crashing))
        }

        fn hot() -> Hot {
            Hot { session: crate::raw::give(local()), drop: drop_here }
        }

        /// The frame's command stream, folded.
        fn drawn(s: &mut dyn Session) -> u64 {
            s.frame(0.0, 200, 100);
            s.list().hash_from(0)
        }

        #[test]
        fn insets_reach_the_library_session() {
            const INSETS: [u32; 4] = [0, 48, 0, 0];
            let (mut bare, mut plain, mut wrapped) = (local(), local(), hot());
            bare.set_insets(INSETS);
            wrapped.set_insets(INSETS);
            let (b, p, w) = (drawn(&mut *bare), drawn(&mut *plain), drawn(&mut wrapped));
            println!("frame hash: insets set {b:#x}, none {p:#x}, through Hot {w:#x} (want the first)");
            assert_ne!(b, p, "setup: the insets do not change the frame, so this cannot see a forward");
            assert_eq!(w, b, "`Hot::set_insets` did not reach the session it wraps");
        }

        /// M92/T92.54: the lifecycle reaches the hook of the program the
        /// library's session runs.
        #[test]
        fn the_lifecycle_reaches_the_library_session() {
            use fulgurite_shell::program::{application, KeyOutcome, Lifecycle};
            use std::sync::atomic::{AtomicU32, Ordering};
            static TOLD: AtomicU32 = AtomicU32::new(0);
            fn hook(_: &mut App, _: Lifecycle) -> KeyOutcome {
                TOLD.fetch_add(1, Ordering::SeqCst);
                KeyOutcome::Handled
            }
            let program = application(App::default).on_lifecycle(hook);
            let mut wrapped =
                Hot { session: crate::raw::give::<Box<dyn Session>>(Box::new(Local::from_program(program, Crashing))), drop: drop_here };
            let redraw = [Lifecycle::Suspended, Lifecycle::Resumed, Lifecycle::LowMemory].map(|l| wrapped.lifecycle(l));
            let told = TOLD.load(Ordering::SeqCst);
            println!("through Hot: the hook was told {told} times (want 3), redraw asked {redraw:?} (want all true)");
            assert_eq!(told, 3, "`Hot::lifecycle` did not reach the session it wraps");
            assert_eq!(redraw, [true; 3]);
        }
    }
}

/// Export a window library's entry points — M37/T37.1.
///
/// ```ignore
/// pub fn program() -> Program<Counter> { application(Counter::build) }
/// fulgurite_reload::export_program!(program);
/// ```
///
/// The stamp (with the shell's fields), `fulgurite_boot`, `fulgurite_drop` and
/// `hot_take_panic`. Every one catches a panic inside the library
/// (M36/T36.4); a session's own methods catch theirs in the session.
///
/// **`fulgurite_boot` takes a program index** (M89/T89.7,
/// `docs/plan-windows.md`): 0 boots `program()`, `n` boots entry `n` of
/// its window table through `OpenProgram::hot`. The table is resolved in
/// the build that is loaded, so a loader holds only the number and never
/// a pointer into a library across a swap (rule 3). An unknown `n` is
/// null, with "no window program n" in `hot_take_panic`.
#[cfg(feature = "window")]
#[macro_export]
macro_rules! export_program {
    ($program:path) => {
        $crate::export_abi_stamp!(&::fulgurite_shell::session::abi_fields());

        /// Boot this build's program `index` with the saved state (null
        /// for none) — M89/T89.7: 0 is `program()`, `n` its window table's
        /// entry `n` (`Program::window_program(n)` booted through
        /// `OpenProgram::hot`), resolved in **this** build, so a window a
        /// loader opens after a swap runs the new build's program. An index
        /// the table has no entry for answers null, with "no window program
        /// n" in `hot_take_panic`.
        ///
        /// # Safety
        /// `(saved, len)` must be a valid readable range, or null.
        #[no_mangle]
        pub unsafe extern "C" fn fulgurite_boot(index: u16, saved: *const u8, len: usize) -> *mut ::core::ffi::c_void {
            let saved = (!saved.is_null()).then(|| unsafe { $crate::raw::bytes(saved, len) });
            $crate::panic::guard(::core::ptr::null_mut(), || {
                let program = $program();
                if index == 0 {
                    return $crate::raw::give($crate::hot::boot(program, saved));
                }
                match program.window_program(index) {
                    ::core::option::Option::Some(entry) => $crate::raw::give(entry.hot(saved)),
                    ::core::option::Option::None => {
                        $crate::panic::refuse(::std::format!("no window program {index}"));
                        ::core::ptr::null_mut()
                    }
                }
            })
        }

        /// Drop a session this library booted.
        ///
        /// # Safety
        /// `p` must come from this build's `fulgurite_boot`, handed back once,
        /// or be null, which does nothing (M49/T49.2).
        #[no_mangle]
        pub unsafe extern "C" fn fulgurite_drop(p: *mut ::core::ffi::c_void) {
            let b = unsafe {
                $crate::raw::take::<::std::boxed::Box<dyn ::fulgurite_shell::session::Session>>(p)
            };
            if let ::core::option::Option::Some(b) = b {
                $crate::panic::guard((), move || drop(b));
            }
        }

        /// Drain the last caught panic's report.
        ///
        /// # Safety
        /// `(buf, cap)` must be a valid writable range or `(null, 0)`.
        #[no_mangle]
        pub unsafe extern "C" fn hot_take_panic(buf: *mut u8, cap: usize) -> usize {
            unsafe { $crate::panic::take(buf, cap) }
        }
    };
}

/// **A checking allocator that knows which side of the boundary it is
/// on** — M102/T102.5 (R-g-robust-5), this crate's unit-test binary only.
///
/// Every allocation carries a header naming the side that made it: the
/// loader, the library, or nobody (a thread that is not watched). A free
/// on a watched thread of a block the *other* side made is counted in
/// [`sided::FOREIGN`]: with two images on two allocators, that free hands
/// one allocator a pointer the other produced. Two images in one process
/// cannot be built inside a test at less than a full framework build, so
/// the library's entry points are stand-ins that switch the side for
/// their bodies (`hot::round_trip`); what is checked is the loader's own
/// handling of the handle, which is where the crossings were.
#[cfg(test)]
pub(crate) mod sided {
    use core::sync::atomic::{AtomicUsize, Ordering};
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;

    pub const OFF: u8 = 0;
    // `LOADER` and `set` are the stand-ins' (`hot`, behind `window`); the
    // crate's test binary without `window` keeps only the allocator.
    #[cfg(feature = "window")]
    pub const LOADER: u8 = 1;
    pub const LIBRARY: u8 = 2;

    std::thread_local! {
        static SIDE: Cell<u8> = const { Cell::new(OFF) };
    }

    /// Frees, on a watched thread, of a block the other side made.
    pub static FOREIGN: AtomicUsize = AtomicUsize::new(0);
    /// Blocks the library side made, so a test can assert it ran.
    pub static LIBRARY_ALLOCS: AtomicUsize = AtomicUsize::new(0);

    /// This thread's side, and the previous one.
    #[cfg(feature = "window")]
    pub fn set(side: u8) -> u8 {
        SIDE.try_with(|c| c.replace(side)).unwrap_or(OFF)
    }

    fn side() -> u8 {
        SIDE.try_with(Cell::get).unwrap_or(OFF)
    }

    /// The header's size: room for the side byte, at the block's alignment.
    fn head(layout: Layout) -> usize {
        layout.align().max(16)
    }

    pub struct Sided;

    // SAFETY: every block is `System`'s, `head` bytes larger at the same
    // (or larger) alignment, and `dealloc` frees exactly what `alloc` got.
    unsafe impl GlobalAlloc for Sided {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let h = head(layout);
            let Ok(outer) = Layout::from_size_align(layout.size() + h, h) else { return core::ptr::null_mut() };
            // SAFETY: `outer` has a non-zero size.
            let base = unsafe { System.alloc(outer) };
            if base.is_null() {
                return base;
            }
            let side = side();
            if side == LIBRARY {
                LIBRARY_ALLOCS.fetch_add(1, Ordering::Relaxed);
            }
            // SAFETY: `base` holds `h >= 16` bytes before the block.
            unsafe {
                base.write(side);
                base.add(h)
            }
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            let h = head(layout);
            // SAFETY: `ptr` is `alloc`'s, `h` past its base.
            let base = unsafe { ptr.sub(h) };
            // SAFETY: the header byte `alloc` wrote.
            let made = unsafe { base.read() };
            let now = side();
            if now != OFF && made != OFF && made != now {
                FOREIGN.fetch_add(1, Ordering::Relaxed);
            }
            // SAFETY: the layout `alloc` used for `base`.
            unsafe { System.dealloc(base, Layout::from_size_align_unchecked(layout.size() + h, h)) };
        }
    }

    #[global_allocator]
    static ALLOC: Sided = Sided;
}
