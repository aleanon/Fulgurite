# M95/T95.19 (the owner's Q10): a reworded sweep line must not read as
# "nothing over the model". fwq_deep's lines renamed: the script reads 0
# of the 42 it needs (depths 3-16, three lines each since M97/T97.16)
# and says so.
CHECK='./scripts/check_stack.sh'
EXPECT="read 0 'stack: partial sweep' lines from fwq_deep, expected 42"
plant() {
    replace fixtures/embedded/src/bin/fwq_deep.rs 'stack: partial sweep depth {depth} first frame' 'stack: partial deep {depth} first frame'
    replace fixtures/embedded/src/bin/fwq_deep.rs 'stack: partial sweep depth {depth} label change' 'stack: partial deep {depth} label change'
    replace fixtures/embedded/src/bin/fwq_deep.rs 'stack: partial sweep depth {depth} caret toggle' 'stack: partial deep {depth} caret toggle'
}
