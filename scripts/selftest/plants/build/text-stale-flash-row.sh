# M96/T96.18 (R-j-embedded-3): the headline's flash-image row read 29,222 B,
# which no build's `.text` + `.rodata` + `.ARM.exidx` summed to (28,730 B
# measured). A flash row moved by 5% must be named.
CHECK='./scripts/check_text.sh'
EXPECT='text: table: headline flash image: doc [0-9,]+ B, measured [0-9,]+ B \(delta -[0-9.]+%, tolerance 1%\) -- STALE'
plant() {
    python3 - <<'PY'
import re, sys
p = "docs/results-embedded.md"
s = open(p).read()
m = re.search(r"^\| Flash image [^|]*\| [^|]*\| \*\*([0-9,]+) B\*\*", s, re.M)
if not m:
    sys.exit("no flash row")
v = int(m.group(1).replace(",", ""))
w = f"{int(v * 1.05):,}"
s = s[:m.start(1)] + w + s[m.end(1):]
open(p, "w").write(s)
print(f"flash row {v} -> {w}")
PY
}
