# M100/T100.7, R-o-platform-1 (tier: build). The tray only drew its mask,
# and the host ran the program's menu hook for any id a native menu posted.
# With the check deleted from `OnMenu::run`, the one way to the hook, a
# disabled tray entry runs `on_menu`, by name.
CHECK='cargo test -q -p fulgurite-shell --test menu_source a_menu_activation_is_judged_by_its_own_menus_mask'
EXPECT='id 1 from Tray: on_menu \[1\], handled true, want ran false'
plant() {
    replace crates/fulgurite-shell/src/menu_hook.rs '        if !enabled(state, id, from, app, tray) {
            return None;
        }
' ''
}
