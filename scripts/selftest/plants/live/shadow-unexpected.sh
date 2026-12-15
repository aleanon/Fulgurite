# I-NEW-3, the other direction (M42/T42.0): the Everything leg built WITH
# the oracle. Once fixed, a leg that does not expect it says so.
CHECK='./scripts/agent_drive.sh'
EXPECT='shadow oracle present in a leg that does not expect it'
plant() {
    # The `leg_bin` line, which builds the leg since M102/T102.13.
    replace scripts/agent_drive.sh 'leg_bin Everything target/release/showcase -- --release -p showcase --features agent,everything' 'leg_bin Everything target/release/showcase -- --release -p showcase --features agent,everything,shadow-oracle'
}
