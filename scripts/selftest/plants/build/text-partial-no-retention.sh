# M92/T92.43 (R-g-emb-4): the partial-update firmware exists to price
# retention on a device, `Recording` over `Streaming`, so its names build
# must link both before its .text is read (the Toggle check's rule).
# With the session replaced by one full repaint it is a smaller, greener
# number that retains nothing.
CHECK='./scripts/check_text.sh'
EXPECT='firmware_partial: 0 retain::Recording symbols linked'
plant() {
    replace fixtures/embedded/src/bin/firmware_partial.rs \
        '    let run = partial_session(&mut p, &mut line, &mut |x, y, px| fold_row(&mut sent, x, y, px));
    let folded = (sent ^ (sent >> 32)) as u32 ^ run.steps[1].px ^ (run.steps[2].px << 8);' \
        '    p.start();
    let run = p.repaint(&mut line, &mut |x, y, px| fold_row(&mut sent, x, y, px));
    let folded = (sent ^ (sent >> 32)) as u32 ^ run.px;'
}
