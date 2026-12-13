#!/usr/bin/env python3
"""Generate core's Unicode tables -- M99/T99.11 (and T99.9), rule 20 of
docs/plan-review-fixes-a78486f0.md: a table core needs is generated into
core from a pinned UCD file with its version cited, and no unicode crate
reaches core or the default window graph.

    python3 scripts/gen_ucd.py            # rewrite crates/fulgurite/src/ucd.rs
    python3 scripts/gen_ucd.py --check    # exit 1 if it is not current

Input: the pinned extracts in crates/fulgurite/ucd/ (DerivedCoreProperties,
GraphemeBreakProperty and emoji-data; T99.9 added the last two) (each names the
upstream file and its sha256 in its header). Output: sorted, merged
inclusive ranges, and the two classed tables as packed `u32` boundaries
(M101/T101.2a). The tables are held to an independent oracle by
crates/fulgurite/tests/ucd.rs (the UCD file parsed by the test itself, and
dev-dependency crates), not by this script.
"""
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
UCD = os.path.join(ROOT, "crates", "fulgurite", "ucd")
OUT = os.path.join(ROOT, "crates", "fulgurite", "src", "ucd.rs")
VERSION = (17, 0, 0)


def data(name):
    """(lo, hi, value fields) per data line of a pinned extract."""
    for line in open(os.path.join(UCD, name), encoding="utf-8"):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        fields = [f.strip() for f in line.split(";")]
        span = fields[0]
        lo, hi = (span.split("..") + [span])[:2]
        yield int(lo, 16), int(hi, 16), fields[1:]


def merged(spans):
    out = []
    for lo, hi in sorted(spans):
        if out and lo <= out[-1][1] + 1:
            out[-1] = (out[-1][0], max(out[-1][1], hi))
        else:
            out.append((lo, hi))
    return out


def ranges(name, rows):
    body = "".join(f"    (0x{lo:04X}, 0x{hi:04X}),\n" for lo, hi in rows)
    return f"pub(crate) static {name}: [(u32, u32); {len(rows)}] = [\n{body}];\n"


# Grapheme_Cluster_Break values, in `ucd::Gcb`'s discriminant order (0 is
# Other, which has no rows).
GCB = ["Other", "CR", "LF", "Control", "Extend", "ZWJ", "Regional_Indicator", "Prepend",
       "SpacingMark", "L", "V", "T", "LV", "LVT"]
# Indic_Conjunct_Break values, in `ucd::InCb`'s order (0 is None).
INCB = ["None", "Consonant", "Extend", "Linker"]


def classed(name, rows):
    """Rows (lo, hi, class) as packed boundaries, `(start << 4) | class`.

    Each entry starts a run of one class that lasts until the next entry;
    a gap between rows is written as a run of class 0, and the last row is
    closed by one. A code point is at most 0x10FFFF (21 bits) and a class
    at most 13, so one `u32` holds both, where a `(u32, u32, u8)` row took
    12 bytes: GCB 16,632 -> 6,936 B and INCB 5,676 -> 3,624 B (M101/T101.2a,
    docs/results-measured-regressions.md).
    """
    out = []  # (start, class)
    end = -1
    for lo, hi, k in sorted(rows):
        assert 0 < k < 16 and hi <= 0x10FFFF and lo > end, (name, lo, hi, k)
        if lo > end + 1 and (not out or out[-1][1] != 0):
            out.append((end + 1, 0))
        if not out or out[-1][1] != k:
            out.append((lo, k))
        end = hi
    out.append((end + 1, 0))
    if out[0] == (0, 0):
        out.pop(0)  # a leading run of class 0 is what an empty prefix answers
    body = "".join(f"    (0x{lo:04X} << 4) | {k},\n" for lo, k in out)
    # `(0x0000 << 4) | 3` and `| 0` are identities clippy refuses; every row
    # keeps the one shape so a reader sees start and class apart.
    return (f"#[allow(clippy::identity_op)]\n"
            f"pub(crate) static {name}: [u32; {len(out)}] = [\n{body}];\n")


def generate():
    dcp = merged((lo, hi) for lo, hi, v in data("DerivedCoreProperties-17.0.0-extract.txt")
                 if v[0] == "Default_Ignorable_Code_Point")
    gcb = [(lo, hi, GCB.index(v[0])) for lo, hi, v in data("GraphemeBreakProperty-17.0.0-extract.txt")]
    incb = [(lo, hi, INCB.index(v[1])) for lo, hi, v in data("DerivedCoreProperties-17.0.0-extract.txt")
            if v[0] == "InCB"]
    pict = merged((lo, hi) for lo, hi, v in data("emoji-data-17.0.0-extract.txt") if v[0] == "Extended_Pictographic")
    v = ".".join(map(str, VERSION))
    return (
        f"//! **GENERATED** by `scripts/gen_ucd.py` from the pinned Unicode {v}\n"
        "//! extracts in `crates/fulgurite/ucd/` -- do not edit (M99/T99.11, rule 20\n"
        "//! of `docs/plan-review-fixes-a78486f0.md`). Held to an independent oracle\n"
        "//! by `crates/fulgurite/tests/ucd.rs`; `python3 scripts/gen_ucd.py --check`\n"
        "//! says whether this file is current.\n"
        "//!\n"
        "//! Inclusive code point ranges, sorted and merged, searched by\n"
        "//! [`in_ranges`]; the two classed tables are packed boundaries, searched\n"
        "//! by [`class_of`]. Nothing here is linked unless a caller is: no core\n"
        "//! measurer asks, so a firmware carries none of it.\n"
        "\n"
        f"/// The Unicode version the tables were generated from.\n"
        f"pub const UNICODE_VERSION: (u8, u8, u8) = ({VERSION[0]}, {VERSION[1]}, {VERSION[2]});\n"
        "\n"
        "/// Whether `c` is in one of `table`'s inclusive ranges.\n"
        "#[inline]\n"
        "pub(crate) fn in_ranges(table: &[(u32, u32)], c: u32) -> bool {\n"
        "    table.binary_search_by(|&(lo, hi)| {\n"
        "        if hi < c {\n"
        "            core::cmp::Ordering::Less\n"
        "        } else if lo > c {\n"
        "            core::cmp::Ordering::Greater\n"
        "        } else {\n"
        "            core::cmp::Ordering::Equal\n"
        "        }\n"
        "    })\n"
        "    .is_ok()\n"
        "}\n"
        "\n"
        "/// `Default_Ignorable_Code_Point` (DerivedCoreProperties.txt).\n"
        + ranges("DEFAULT_IGNORABLE", dcp)
        + "\n"
        "/// The class of the code point `c` in [`GCB`] or [`INCB`]: the class of the\n"
        "/// last boundary at or before `c` (0 before the first). Each entry is\n"
        "/// `(start << 4) | class` and starts a run that lasts until the next\n"
        "/// (M101/T101.2a). Out of line: inlined, its search was copied into\n"
        "/// `grapheme_end`, `incb_of` and `fit::cut`, +368 B of `.text` in the\n"
        "/// default window; it runs only for non-ASCII characters.\n"
        "#[inline(never)]\n"
        "pub(crate) fn class_of(table: &[u32], c: u32) -> u8 {\n"
        "    match table.partition_point(|&b| b >> 4 <= c) {\n"
        "        0 => 0,\n"
        "        i => (table[i - 1] & 0xF) as u8,\n"
        "    }\n"
        "}\n"
        "\n"
        "/// `Grapheme_Cluster_Break` (auxiliary/GraphemeBreakProperty.txt), its\n"
        f"/// value as the index into {GCB} (M99/T99.9).\n"
        + classed("GCB", gcb)
        + "\n"
        "/// `InCB`, Indic_Conjunct_Break (DerivedCoreProperties.txt), its value\n"
        f"/// as the index into {INCB} (M99/T99.9).\n"
        + classed("INCB", incb)
        + "\n"
        "/// `Extended_Pictographic` (emoji/emoji-data.txt) (M99/T99.9).\n"
        + ranges("EXTENDED_PICTOGRAPHIC", pict)
    )


def main():
    text = generate()
    if "--check" in sys.argv[1:]:
        cur = open(OUT, encoding="utf-8").read() if os.path.exists(OUT) else ""
        if cur != text:
            print("gen_ucd: FAIL -- crates/fulgurite/src/ucd.rs is not what scripts/gen_ucd.py generates; run it")
            sys.exit(1)
        print("gen_ucd: ok -- crates/fulgurite/src/ucd.rs is current")
        return
    open(OUT, "w", encoding="utf-8").write(text)
    print(f"gen_ucd: wrote {os.path.relpath(OUT, ROOT)}")


if __name__ == "__main__":
    main()
