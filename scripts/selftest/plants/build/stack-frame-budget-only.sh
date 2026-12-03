# M95/T95.19 (R-i-close-8): the other direction -- a frame of the tree is
# judged against its model, so printing it '(budget only)' would take it
# out of that judgement. Refused by name.
CHECK='./scripts/check_stack.sh'
EXPECT="warm frame is printed '\(budget only\)', but a frame or a partial update is judged against its model"
plant() {
    replace fixtures/embedded/src/bin/fwq.rs '"stack: warm frame {warm} B / 4096 (model {model})"' '"stack: warm frame {warm} B / 4096 (budget only)"'
}
