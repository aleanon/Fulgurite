# M100/T100.35, R-o-platform-4 (tier: build): the assistive-technology arm
# asking a bare platform redraw again, which presents whatever the damage
# and is never the window's own frame.
CHECK='cargo test -q -p fulgurite-source-index --test redraw_reasons'
EXPECT='lib\.rs:[0-9]+ `request_redraw` in [A-Za-z_:]+: a platform redraw outside `Slot::ask_redraw`'
plant() {
    replace crates/fulgurite-winit/src/lib.rs '                        slot.ask_input_redraw(now);
                    }
                }' '                        if let Some(w) = &slot.window {
                            w.request_redraw();
                        }
                    }
                }'
}
