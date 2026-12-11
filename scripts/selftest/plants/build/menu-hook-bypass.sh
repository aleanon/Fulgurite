# M100/T100.7, R-o-platform-1, rule 22 (tier: build). The compiler holds
# the family: the menu hook's `fn` is private to `menu_hook.rs`, so a
# second call site that skips `OnMenu::run`'s mask check does not compile.
CHECK='cargo check -q -p fulgurite-shell'
EXPECT='field `0` of struct `OnMenu` is private'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs '        let Some(hook) = self.on_menu else { return false };
        match hook.run(' '        let Some(hook) = self.on_menu else { return false };
        let _ = (hook.0)(app.state_mut(), id);
        match hook.run('
}
