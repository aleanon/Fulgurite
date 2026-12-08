# M99/T99.10, R-n-text-3 (tier: build, it runs a test). Common's
# resolution skipped: a run that starts with Common characters never takes
# the script it meets next, so it never splits at a script change and
# rustybuzz guesses from its first letter. "(Hi) किस्त" in Noto Sans
# Devanagari keeps its i-matra after ka and a bare virama, by name.
CHECK='cargo test -q -p fulgurite-text --test script_runs r8s_pairs'
EXPECT='Noto Sans Devanagari: kist after \(Hi\) \[795, 0, 0, 796, 3, 25, 67, 60, 81, 40\]'
plant() {
    replace crates/fulgurite-text/src/lib.rs \
        "                    Some((s, r, f, None)) => run = Some((s, r, f, script))," \
        "                    Some((_, _, _, None)) => {}"
}
