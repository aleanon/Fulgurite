# M100/T100.8, R-o-agent-reload-macros-1 (tier: build, it compiles the
# index). The line-break scan read the widgets crate alone, so the shell's
# `ends_in_break` spelled the predicate's set out where it could drift. With
# that literal set restored and no reason, the widened scan names it.
CHECK='cargo test -q -p fulgurite-source-index --test line_breaks'
EXPECT="crates/fulgurite-shell/src/text.rs:[0-9]+ '\\\\n' in \`matches!\` in \`ends_in_break\` -- NO REASON"
plant() {
    replace crates/fulgurite-shell/src/text.rs '        .is_some_and(|g| fulgurite::text::ends_line(g.parent))' "        .is_some_and(|g| matches!(g.parent, '\\n' | '\\r' | '\\u{2028}'))"
}
