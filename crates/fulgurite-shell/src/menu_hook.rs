//! **The program's menu hook, reachable only through its check** —
//! M100/T100.7 (`docs/plan-review-fixes-fc924cb5.md`, R-o-platform-1,
//! rule 22).
//!
//! [`OnMenu`] holds the `fn` [`Program::on_menu`](crate::program::Program::on_menu)
//! installed, in a field private to this module, so the one way to call it
//! is [`OnMenu::run`], which first asks whether the chosen entry is enabled
//! in the menu it came from. The compiler holds the family: a second call
//! site that skipped the check would have to read the field, and cannot.
//!
//! **Which menu** is the caller's to say ([`Chosen`]): an id alone cannot
//! be checked, because a program's menus are separate tables whose masks
//! are indexed by entry position and whose ids nothing makes unique. A
//! native activation carries its [`MenuSource`] on
//! [`Event::Menu`](fulgurite::Event::Menu); an accelerator is the
//! application menu's. A **drawn** list's choice (`Node::take_menu`) is
//! judged by the widget that drew it: its rows are the widget's own table
//! and mask (`CommandList` refuses a disabled row before it records a
//! choice), which the host holds no copy of, so there is nothing here to
//! check it against a second time.

use fulgurite::event::App;
use fulgurite::menu::MenuSource;

use crate::program::{KeyOutcome, MenuHook, ProgramMenu};
use crate::tray::TraySpec;

/// Where a chosen id came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    /// A menu the host holds: judged by that menu's mask.
    From(MenuSource),
    /// A drawn list's row, already judged by the list's own mask.
    Drawn,
}

/// The program's menu hook. Its `fn` is private to this module.
pub(crate) struct OnMenu<A: App>(MenuHook<A>);

impl<A: App> Clone for OnMenu<A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<A: App> Copy for OnMenu<A> {}

impl<A: App> OnMenu<A> {
    pub(crate) fn new(hook: MenuHook<A>) -> Self {
        OnMenu(hook)
    }

    /// **Run the hook for `id`, if its menu enables it**: what the hook
    /// answered, or `None` when the entry is refused ([`enabled`]).
    pub(crate) fn run(
        self,
        state: &mut A::State,
        id: u32,
        from: Chosen,
        app: Option<ProgramMenu<A>>,
        tray: Option<TraySpec<A>>,
    ) -> Option<KeyOutcome> {
        if !enabled(state, id, from, app, tray) {
            return None;
        }
        Some((self.0)(state, id))
    }
}

/// **Whether `id` is an enabled entry of the menu it came from**: its first
/// position in that menu's entries (a menu's sections flattened, as the
/// mask counts them) has its mask bit set. An id the menu does not hold, or
/// a menu the program never declared, is not enabled. A drawn row is
/// ([`Chosen::Drawn`]).
pub(crate) fn enabled<A: App>(
    state: &A::State,
    id: u32,
    from: Chosen,
    app: Option<ProgramMenu<A>>,
    tray: Option<TraySpec<A>>,
) -> bool {
    match from {
        Chosen::Drawn => true,
        Chosen::From(MenuSource::App) => app.is_some_and(|m| {
            let at = m.sections.iter().flat_map(|s| s.entries.iter()).position(|e| e.id == id);
            at.is_some_and(|n| (m.enabled)(state).enabled(n))
        }),
        Chosen::From(MenuSource::Tray) => tray.is_some_and(|t| {
            let at = t.menu.iter().position(|e| e.id == id);
            at.is_some_and(|n| (t.enabled)(state).enabled(n))
        }),
    }
}
