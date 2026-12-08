#!/usr/bin/env python3
"""Generate core's Unicode tables -- M99/T99.11 (and T99.9), rule 20 of
docs/plan-review-fixes-a78486f0.md: a table core needs is generated into
core from a pinned UCD file with its version cited, and no unicode crate
reaches core or the default window graph.

    python3 scripts/gen_ucd.py            # rewrite crates/fulgurite/src/ucd.rs
    python3 scripts/gen_ucd.py --check    # exit 1 if it is not current

Input: the pinned extracts in crates/fulgurite/ucd/ (each names the
upstream file and its sha256 in its header). Output: sorted, merged
inclusive ranges. The tables are held to an independent oracle by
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


def generate():
    dcp = merged((lo, hi) for lo, hi, v in data("DerivedCoreProperties-17.0.0-extract.txt")
                 if v[0] == "Default_Ignorable_Code_Point")
    v = ".".join(map(str, VERSION))
    return (
        f"//! **GENERATED** by `scripts/gen_ucd.py` from the pinned Unicode {v}\n"
        "//! extracts in `crates/fulgurite/ucd/` -- do not edit (M99/T99.11, rule 20\n"
        "//! of `docs/plan-review-fixes-a78486f0.md`). Held to an independent oracle\n"
        "//! by `crates/fulgurite/tests/ucd.rs`; `python3 scripts/gen_ucd.py --check`\n"
        "//! says whether this file is current.\n"
        "//!\n"
        "//! Inclusive code point ranges, sorted and merged, searched by\n"
        "//! [`in_ranges`]. Nothing here is linked unless a caller is: no core\n"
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
