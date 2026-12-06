# M97/T97.9 (R-k-gates-2), moved to the index by M98/T98.10 (tier: build):
# a bare call over several lines through a receiver chain, in a function
# ALLOW names -- where only the spelled-out `#[allow(..)] let _ =` passes,
# so a second, unexplained discard cannot hide behind the first.
CHECK='cargo test -q -p fulgurite-source-index --test dispatch_answers'
EXPECT='lib\.rs:[0-9]+: `paste_as_typing` discards what `dispatch_now` answered \(a statement\)'
plant() {
    replace crates/fulgurite-shell/src/lib.rs 'let took = self.driver.dispatch_now(&mut parts!(self), &ev, &mut consumed);' 'self.driver
                .dispatch_now(
                    &mut parts!(self),
                    &ev,
                    &mut consumed,
                );
            let took = false;'
}
