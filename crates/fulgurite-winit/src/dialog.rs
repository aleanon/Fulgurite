//! Platform file and folder pickers — `docs/plan-capabilities.md`
//! T15.11. [`Dialogs`] opens a file, saves one and picks a folder; T15.11
//! named colour and font pickers too, and none was built (M99/T99.28).
//!
//! Behind the default-off `dialogs` feature, and **the measurement is
//! why rather than a formality**: `rfd` costs **79 crates**
//! (218 → 297, 2026-09-07) against `clipboard`'s 11 and `a11y`'s 62.
//! It is the most expensive optional thing in this workspace.
//!
//! The `gtk3` backend was chosen over `xdg_portal` on the same
//! measurement: the `xdg_portal` backend costs **273** crates (218 → 491),
//! because it pulls an async runtime for a dialog this framework opens
//! synchronously. Neither is cheap, which is why the feature is off and
//! why the number is written down where someone deciding can see it.
//!
//! Without the feature the type still exists and every call returns
//! `None`, so a host needs no `cfg` around its "Open…" handler and an
//! application built without dialogs still compiles and still runs.
//!
//! **The same on Android and iOS, with the feature on** (M92/T92.24,
//! R-g-close-5): `rfd` has no back end for either, and until M92 the
//! feature failed there inside `rfd`'s own source (13 errors, the first
//! E0277 in its `file_dialog.rs`), so one manifest could not serve a
//! desktop and a phone. `rfd` is a dependency of the desktop targets
//! only now, and on a phone every call returns `None`. `just
//! cross-check` type-checks the feature for both.
//!
//! **No turnkey path opens one** (M54/T54.7, R15-F5): nothing in any
//! crate, example or fixture calls [`Dialogs`], and there is no test —
//! `rfd` has no mock backend. `docs/plan-capabilities.md` T15.11 records
//! it as shipped types, never assembled.

/// The platform's pickers.
///
/// A unit struct rather than a handle: `rfd` opens each dialog fresh,
/// and holding state would imply a lifetime it does not have. It exists
/// so the no-feature build has something to call.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dialogs;

impl Dialogs {
    pub fn new() -> Self {
        Dialogs
    }

    /// Ask for one file to open. `None` if the user cancelled — or if
    /// the feature is off, or the target is a phone, which a caller
    /// cannot distinguish and does not need to: there is no file either
    /// way.
    #[cfg(all(feature = "dialogs", not(any(target_os = "android", target_os = "ios"))))]
    pub fn open_file(&self) -> Option<std::path::PathBuf> {
        rfd::FileDialog::new().pick_file()
    }

    /// Without the feature, and on Android and iOS, there is no picker.
    #[cfg(not(all(feature = "dialogs", not(any(target_os = "android", target_os = "ios")))))]
    pub fn open_file(&self) -> Option<std::path::PathBuf> {
        None
    }

    /// Ask where to save.
    #[cfg(all(feature = "dialogs", not(any(target_os = "android", target_os = "ios"))))]
    pub fn save_file(&self) -> Option<std::path::PathBuf> {
        rfd::FileDialog::new().save_file()
    }

    #[cfg(not(all(feature = "dialogs", not(any(target_os = "android", target_os = "ios")))))]
    pub fn save_file(&self) -> Option<std::path::PathBuf> {
        None
    }

    /// Ask for a folder.
    #[cfg(all(feature = "dialogs", not(any(target_os = "android", target_os = "ios"))))]
    pub fn pick_folder(&self) -> Option<std::path::PathBuf> {
        rfd::FileDialog::new().pick_folder()
    }

    #[cfg(not(all(feature = "dialogs", not(any(target_os = "android", target_os = "ios")))))]
    pub fn pick_folder(&self) -> Option<std::path::PathBuf> {
        None
    }
}
