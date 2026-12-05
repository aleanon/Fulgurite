# M97/T97.9 (R-k-gates-2): a bare call that spans several lines, through a
# receiver chain (`self.driver`), the spelling the line scan read as used
# because its first line does not end in `);`.
CHECK='./scripts/check_dispatch_marks.sh'
EXPECT='lib\.rs:[0-9]+: `paste_as_typing` discards what `dispatch_now` answered \(bare call\)'
plant() {
    replace crates/fulgurite-shell/src/lib.rs 'let took = self.driver.dispatch_now(&mut parts!(self), &ev, &mut consumed);' 'self.driver
                .dispatch_now(
                    &mut parts!(self),
                    &ev,
                    &mut consumed,
                );
            let took = false;'
}
