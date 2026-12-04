# M96/T96.18 (R-j-embedded-3): the binaries table under the headline sat
# M92 group 8's figures for two milestones (firmware_interactive 35,208 B
# against a linked 36,126) because only the paint-only headline row was
# compared. A row moved by 5% must be named.
CHECK='./scripts/check_text.sh'
EXPECT='text: table: firmware_partial size: doc [0-9,]+ B, measured [0-9,]+ B \(delta -[0-9.]+%, tolerance 1%\) -- STALE'
plant() {
    python3 - <<'PY'
import re, sys
p = "docs/results-embedded.md"
s = open(p).read()
m = re.search(r"^\| `firmware_partial` \| \*\*([0-9,]+)\*\* \|", s, re.M)
if not m:
    sys.exit("no firmware_partial row")
v = int(m.group(1).replace(",", ""))
w = f"{int(v * 1.05):,}"
s = s[:m.start(1)] + w + s[m.end(1):]
open(p, "w").write(s)
print(f"firmware_partial row {v} -> {w}")
PY
}
