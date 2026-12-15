# M102/T102.13 (R-g-close-52): a live script that builds after a leg ran
# -- a cargo build appended after motion-present's last leg, the shape
# idle-count had (R-g-close-28) -- must be named.
CHECK='python3 scripts/check_builds_before_legs.py'
EXPECT='FAIL -- 18 scripts with legs, 1 building after their first leg'
plant() {
    append scripts/motion_present.sh 'cargo build --release -q -p showcase --features agent'
}
