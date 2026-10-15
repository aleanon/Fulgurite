# M47/T47.0 (R7-F11): a comment citing idle numbers from a doc with no
# Idle heading -- four comments cited results-frame-cost.md before it had
# one. docs/plan-lss.md exists (so check_doc_paths is satisfied) and has
# no Idle heading. (M91/T91.53, R-scripts-gates-9.)
CHECK='./scripts/check_idle_citations.sh'
EXPECT='[1-9][0-9]* citing a file with no Idle heading'
plant() {
    append crates/fulgurite/src/lib.rs \
        '// planted: this keeps the idle frame numbers in `docs/plan-lss.md` true.'
}
applied() { ! grep -qiE '^#+ .*\bidle\b' docs/plan-lss.md; }
