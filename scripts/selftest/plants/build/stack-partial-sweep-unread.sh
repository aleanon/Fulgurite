# M95/T95.19 (the owner's Q10): a reworded sweep line must not read as
# "nothing over the model". fwq_deep's lines renamed: the script reads 0
# of the 168 it needs (depths 3-16, three lines each since M97/T97.16, on
# four shapes since M98/T98.24) and says so.
CHECK='./scripts/check_stack.sh'
EXPECT="read 0 'stack: partial sweep' lines from fwq_deep, expected 168"
plant() {
    replace fixtures/embedded/src/bin/fwq_deep.rs 'let s = "stack: partial sweep";' 'let s = "stack: partial deep";'
}
