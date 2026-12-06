# M98/T98.1, R-m-core-frame-1 (tier: build, it runs the matrix). Pass 1
# without its bound at the modal's root: what the dialog's panel declined
# (a press on its words, a character) reaches a page ancestor.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix trap'
EXPECT='Trap x Ev\(PointerDown\): [0-9]+ failures, first: .*press on the modal.s'
plant() {
    replace crates/fulgurite/src/pass.rs \
        '            if i == root || table[i].parent == crate::desc::NO_PARENT {
                break;
            }
            i = table[i].parent as usize;
        }
    }
    ctx.row = row0;' \
        '            if table[i].parent == crate::desc::NO_PARENT {
                break;
            }
            i = table[i].parent as usize;
        }
    }
    ctx.row = row0;'
}
