// **Every method of `Session` and `FrameSource`, as one token list** —
// M98/T98.4 (`docs/plan-review-fixes-f0cbf519.md`, R-m-shell-1, Q6).
//
// M36's guard was a hand list of the entries that reach application code,
// and it missed `Session::cursor` (R-m-shell-1). So the list is held by
// the compiler: [`session_entries!`] hands it to a callback, and
// `tests/session_guard.rs` writes from it both an enum of the names and
// an `impl Session` / `impl FrameSource` that forwards every method. Both
// traits have no provided method, so the impl does not compile with a
// method missing (E0046) or one too many (E0407): the list is the traits'
// method set. Each name is then decided by an exhaustive `match` there
// (guarded, caught or unreached, asserted), and by the event matrix's
// `entry_rows` (`crates/fulgurite-widgets/tests/event_matrix.rs`), which
// includes this file for the names alone.
//
// One entry: `name [ref|mut] (args) -> ret;`. The types are written as
// paths the shell's tests can resolve; a callback that only wants the
// names ignores them. Included with `include!`, so this is not a module.

#[allow(unused_macros)]
macro_rules! session_entries {
    ($then:ident) => {
        $then! {
            frame_source {
                list [ref] () -> &fulgurite::display::DisplayList;
                take_damage_for_age [mut] (age: u8) -> fulgurite::retain::Damage;
                timings [ref] () -> (u64, u64);
                images [ref] () -> Option<&dyn fulgurite::ImageSource>;
            }
            session {
                post [mut] (ev: fulgurite::Event) -> ();
                copy [mut] () -> Option<String>;
                has_focus [ref] () -> bool;
                focus [ref] () -> Option<u32>;
                paste [mut] (text: &str) -> Option<usize>;
                compose [mut] (c: fulgurite::event::Composition<'_>) -> bool;
                caret_rect [mut] () -> Option<[f32; 4]>;
                set_scale [mut] (scale: f32) -> ();
                scale [ref] () -> f32;
                to_logical [ref] (x: f32, y: f32) -> (f32, f32);
                resize [mut] (width: u32, height: u32) -> ();
                set_insets [mut] (insets: [u32; 4]) -> ();
                lifecycle [mut] (l: fulgurite_shell::program::Lifecycle) -> bool;
                frame [mut] (dt_ms: f32, width: u32, height: u32) -> bool;
                failed [ref] () -> bool;
                retry [mut] () -> bool;
                title [ref] () -> std::borrow::Cow<'static, str>;
                cursor [mut] () -> fulgurite::style::Cursor;
                next_deadline_ms [mut] () -> Option<f32>;
                poll_ms [mut] () -> Option<f32>;
                poll [mut] () -> bool;
                more_deferred [ref] () -> bool;
                set_waker [mut] (waker: std::sync::Arc<dyn fulgurite::inbox::Waker>) -> ();
                page [ref] () -> fulgurite::Color;
                agent [mut] (req: &str, screen: &mut dyn fulgurite_shell::session::Screen) -> String;
                agent_frame_done [mut] (timing: fulgurite_shell::session::FrameTimes) -> ();
                save [ref] () -> Vec<u8>;
                take_restore_log [mut] () -> String;
                reissued [ref] () -> fulgurite_shell::Reissued;
                repaint_all [mut] () -> ();
                damage [ref] () -> fulgurite::retain::Damage;
                a11y_tree [ref] () -> Option<fulgurite_shell::session::A11yTree>;
                a11y_action [mut] (target: u64, action: fulgurite::Action) -> bool;
                shape [ref] () -> u64;
                wants_quit [ref] () -> bool;
                font_source [ref] () -> fulgurite_shell::fonts::FontSource;
                set_fonts [mut] (fonts: Option<std::sync::Arc<dyn fulgurite_shell::fonts::Fonts>>) -> ();
                shaders [ref] () -> fulgurite_shell::shader::ShaderTable<'_>;
                take_requests [mut] () -> Vec<fulgurite_shell::request::Outgoing>;
                answer [mut] (tag: u64, a: fulgurite::request::Answer<'_>) -> ();
                tray_model [ref] () -> Option<fulgurite_shell::tray::TrayModel>;
                menu_state [mut] () -> Option<fulgurite::menu::MenuMask>;
                start_carried [mut] () -> ();
                forget_held_keys [mut] () -> ();
            }
        }
    };
}

/// **The names alone**: `enum SessionEntry` with `ALL`, one variant per
/// method of either trait, spelled as the method is.
#[allow(unused_macros)]
macro_rules! session_entry_enum {
    (
        frame_source { $( $f:ident [$fk:ident] ( $($fa:ident : $ft:ty),* ) -> $fr:ty ; )* }
        session { $( $s:ident [$sk:ident] ( $($sa:ident : $st:ty),* ) -> $sr:ty ; )* }
    ) => {
        #[allow(non_camel_case_types, dead_code)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        enum SessionEntry { $( $f, )* $( $s, )* }

        #[allow(dead_code)]
        impl SessionEntry {
            const ALL: &'static [SessionEntry] = &[ $( SessionEntry::$f, )* $( SessionEntry::$s, )* ];
        }
    };
}
