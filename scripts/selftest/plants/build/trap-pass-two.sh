# M98/T98.1, R-m-core-frame-1 (tier: build, it runs the matrix). Pass 2
# without its bound at the modal's root: a click on the dialog's words,
# which nothing in the panel handles, runs a page ancestor's handler.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix trap'
EXPECT='Trap x Ev\(PointerUp\): [0-9]+ failures, first: .*press and release on the modal.s words .*handlers ran'
plant() {
    replace crates/fulgurite/src/pass.rs \
        '        if i == root || table[i].parent == crate::desc::NO_PARENT {
            return false;
        }
        i = table[i].parent as usize;
    }
}

/// **A platform'"'"'s Click on a row'"'"'s control**' \
        '        if table[i].parent == crate::desc::NO_PARENT {
            return false;
        }
        i = table[i].parent as usize;
    }
}

/// **A platform'"'"'s Click on a row'"'"'s control**'
}
