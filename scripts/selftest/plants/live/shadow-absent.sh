# I-NEW-3 (M42/T42.0): agent_drive.sh's oracle leg (M41/T41.2b) built WITHOUT the
# shadow oracle. `if sh.get("supported"):` had no else, so the leg passed
# having compared nothing. Once fixed, a leg that expects the oracle
# refuses a build without it ("cannot say" is never "no").
CHECK='./scripts/agent_drive.sh'
EXPECT='expected the shadow oracle in this build'
plant() {
    # The `leg_bin` line, which builds the leg since M102/T102.13.
    replace scripts/agent_drive.sh 'leg_bin Boundaries+oracle target/release/showcase -- --release -p showcase --features agent,shadow-oracle' 'leg_bin Boundaries+oracle target/release/showcase -- --release -p showcase --features agent'
}
