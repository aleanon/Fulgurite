# M100/T100.11 (tier: build). A scan's `// cannot-see:` line is the only
# thing that excuses a corpus member it misses: dropped, the scan is named.
CHECK='cargo test -q -p fulgurite-source-index --test corpus'
EXPECT='red: dispatch_answers misses call\.macro_tokens'
plant() {
    drop_lines tools/source-index/tests/dispatch_answers.rs '// cannot-see: call.macro_tokens'
}
