# M98/T98.9, R-m-gates-7 (tier: build, it runs the catalogue). `Pin`, a
# two-row wrapper, lays its child out through a helper (`fulgurite::ops::lay_in_margin`) -- a spelling
# check_wrappers.sh's `<binding>.layout(` could not see -- and its
# `own-size:` case is gone. The program finds it a container by its
# table (its child's row), whatever the spelling, and names it.
CHECK='cargo test -q -p fulgurite-widgets --features a11y --test a11y_roles every_catalogue_container'
EXPECT='with no `own-size: <Type>` case in wrapper_contract.rs: \["Pin \(#Pin: 1 child rows'
plant() {
    replace crates/fulgurite-widgets/src/surface.rs '            max_h: (own.max_h - self.y).max(0.0),
        };
        let c = self.content.layout(cx, inner, style, st, i + Self::AT);' '            max_h: (own.max_h - self.y).max(0.0),
        };
        let c = fulgurite::ops::lay_in_margin(&mut self.content, cx, inner.min_w, inner.max_w, inner.min_h, inner.max_h, style, st, i + Self::AT, true);'
    drop_lines crates/fulgurite-shell/tests/wrapper_contract.rs '// own-size: Pin'
}
