# M95/T95.16 (R-i-embedded-2, the owner's Q2): a partial update -- the
# path a panel without a framebuffer runs, `Recording` over `Streaming`
# into a band -- used about 1.7x the cold-frame model, and check_stack.sh
# judged only `*frame` lines against a model, so its "partial update"
# lines were held to the 4 KB budget alone. A 512 B local in
# `Partial::update` (a frame that grew, which no depth can show) must be
# named against the partial path's own model.
CHECK='./scripts/check_stack.sh'
EXPECT='partial update, (label change|caret toggle) used [0-9]+ B, above the partial-path model'
plant() {
    replace fixtures/embedded/src/lib.rs \
        '        pass::layout_with(&mut self.dev.ui, &mut cx, &self.sty, &mut self.st, VIEW);
        self.inv.clear();' \
        '        pass::layout_with(&mut self.dev.ui, &mut cx, &self.sty, &mut self.st, VIEW);
        // PLANTED: a 512 B local on the partial path.
        let pad = core::hint::black_box([0u8; 512]);
        core::hint::black_box(&pad);
        self.inv.clear();'
}
