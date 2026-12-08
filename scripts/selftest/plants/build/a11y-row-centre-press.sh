# M99/T99.7, R-n-shell-1 (tier: build, it runs the action gate). A
# platform's Click on a row pressed and released at the row's centre,
# answering true: the press reached whatever lay there, the control under
# a scroller's clipped half above all. Restored for arena ids, the row
# fixture names the half-visible row and the control it pressed.
CHECK='cargo test -q -p fulgurite-shell --features a11y,session --test a11y_actions_land a_rows_click'
EXPECT='\(a\) row 2: routed true, row 2 0 / #delete 1'
plant() {
    replace crates/fulgurite-shell/src/session.rs '            shown && h.activate_row(owner, row, template)' '            let _ = (owner, row, template); let b = tree.nodes.iter().find(|(id, _)| id.0 == target).and_then(|(_, n)| n.bounds()); shown && b.is_some_and(|b| { let (x, y) = h.to_logical(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32); h.post(fulgurite::Event::down(x, y)); h.post(fulgurite::Event::up(x, y)); true })'
}
