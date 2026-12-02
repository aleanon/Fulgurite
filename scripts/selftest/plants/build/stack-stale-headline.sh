# M95/T95.16 (R-i-embedded-1): docs/results-embedded.md's Stack row said
# a 1,288 B cold frame while `just stack` read 1,328 B, at the model, and
# nothing compared them -- the doc showed 40 B of room the gate did not
# have. Moving the headline's cold frame by ~5% must be named (tolerance
# 1%, as check_text.sh holds `.text`).
CHECK='./scripts/check_stack.sh'
EXPECT='the headline in docs/results-embedded.md states a [0-9]+ B cold frame, -?[0-9.]+% off'
plant() {
    python3 - <<'PY'
import re, sys
p = "docs/results-embedded.md"
s = open(p).read()
m = re.search(r"^\| Stack \| [^|]*\| \*\*([0-9,]+) B\*\* a cold frame", s, re.M)
if not m:
    sys.exit("no headline Stack row")
v = int(m.group(1).replace(",", ""))
w = f"{int(v * 0.95):,}"
s = s[:m.start(1)] + w + s[m.end(1):]
open(p, "w").write(s)
print(f"headline {v} -> {w}")
PY
}
