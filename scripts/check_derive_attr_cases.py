#!/usr/bin/env python3
"""M97/T97.22: every attribute every derive declares is refused, by a
compile-fail case, when given an unknown key, a duplicate, or nothing.

WHY. R-k-agent-reload-macros-2 and -3 were attributes the derive declared
and then accepted and ignored on one side: a type-level `#[reload(keep)]`,
a static class after a dynamic one, an empty class name. M55/T55.2 had
written "each key once, and nothing ignored" and pinned the cases it
thought of; nothing enumerated the attributes to ask which cells were
missing. The first run of this matrix found four more (R-k-close-18):
`#[widget_class()]`, `dynamic()`, a field's `#[reload()]` and `#[app()]`
named nothing and compiled.

WHAT. The attributes are read from the derives themselves: every
`#[proc_macro_derive(Name, attributes(a, b, ..))]` in
crates/fulgurite-macros/src/lib.rs, however it is laid out across lines.
Each must have a row in CASES below with three cells -- `unknown`,
`duplicate`, `empty` -- each naming a `tests/ui/fail_*.rs` that writes the
attribute (`#[name`) and has a `.stderr` (trybuild compares it with the
compiler, so the case is one the `ui` test has seen fail). A bare flag
(`#[tree]`, `#[state]`) has no empty value: its `empty` cell is FLAG, and
its `unknown` case's `.stderr` must say "takes no arguments", so a flag
is a flag in the derive and not only in this table. A row for an
attribute no derive declares is stale and fails too.

This reads source (rule 1's last resort): which attributes a derive
declares has no run-time property. Its plants
(scripts/selftest/plants/static/derive-attr-*) add an attribute to a
derive's list written across lines, and drop a case's `.stderr`.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "crates/fulgurite-macros/src/lib.rs"
UI = ROOT / "crates/fulgurite-macros/tests/ui"

FLAG = "a bare flag: no value to leave empty"

CASES = {
    "widget": {"unknown": "fail_widget_unknown_key", "duplicate": "fail_widget_key_twice",
               "empty": "fail_widget_empty_list"},
    "widget_id": {"unknown": "fail_widget_id_key", "duplicate": "fail_widget_id_twice",
                  "empty": "fail_widget_id_empty"},
    "widget_class": {"unknown": "fail_widget_class_unknown_key",
                     "duplicate": "fail_widget_class_static_after_dynamic",
                     "empty": "fail_widget_class_empty_list"},
    "reload": {"unknown": "fail_reload_unknown_mode", "duplicate": "fail_reload_twice",
               "empty": "fail_reload_empty_list"},
    "tree": {"unknown": "fail_tree_with_args", "duplicate": "fail_tree_twice", "empty": FLAG},
    "state": {"unknown": "fail_state_with_args", "duplicate": "fail_state_twice", "empty": FLAG},
    "bind": {"unknown": "fail_bind_unknown_key", "duplicate": "fail_bind_with_twice",
             "empty": "fail_bind_empty"},
    "app": {"unknown": "fail_app_unknown_key", "duplicate": "fail_app_key_twice",
            "empty": "fail_app_empty_list"},
}

KINDS = ("unknown", "duplicate", "empty")

DERIVE = re.compile(r"#\[\s*proc_macro_derive\s*\(\s*(\w+)\s*,\s*attributes\s*\(([^)]*)\)", re.S)


def main():
    src = SRC.read_text(encoding="utf-8")
    declared = {}
    for m in DERIVE.finditer(src):
        for a in m.group(2).split(","):
            a = a.strip()
            if a:
                declared.setdefault(a, []).append(m.group(1))
    bad = []
    for attr, derives in sorted(declared.items()):
        row = CASES.get(attr)
        if row is None:
            bad.append(f"`#[{attr}]` ({', '.join(derives)}) has no row: no unknown-key, duplicate or empty case")
            continue
        for kind in KINDS:
            case = row.get(kind)
            if case is None:
                bad.append(f"`#[{attr}]` has no {kind} case")
                continue
            if case == FLAG:
                unknown = UI / f"{row['unknown']}.stderr"
                if not (unknown.exists() and "takes no arguments" in unknown.read_text(encoding="utf-8")):
                    bad.append(f"`#[{attr}]` is listed as a bare flag, but {row['unknown']}.stderr does not say "
                               f"it takes no arguments")
                continue
            rs, stderr = UI / f"{case}.rs", UI / f"{case}.stderr"
            if not rs.exists() or not stderr.exists():
                bad.append(f"`#[{attr}]` {kind}: {case}.rs or its .stderr is missing")
                continue
            if not re.search(r"#\[\s*" + re.escape(attr) + r"\b", rs.read_text(encoding="utf-8")):
                bad.append(f"`#[{attr}]` {kind}: {case}.rs never writes `#[{attr}`")
    for attr in sorted(set(CASES) - set(declared)):
        bad.append(f"`#[{attr}]` has a row but no derive declares it: a stale row")
    for b in bad:
        print(f"derive-attr-cases: {b}")
    cells = sum(1 for a in declared if a in CASES for k in KINDS)
    flags = sum(1 for a in declared if CASES.get(a, {}).get("empty") == FLAG)
    print(f"derive-attr-cases: {len(declared)} attributes declared by {len(set(DERIVE.findall(src)))} derives "
          f"({', '.join(sorted(declared))}); {cells} cells, {flags} of them a bare flag's empty; "
          f"{len(bad)} missing or wrong (bound 0)")
    # Positive control: a parse that found no derive would pass.
    if len(declared) < 8:
        print(f"derive-attr-cases: read {len(declared)} attributes -- the parse is blind", file=sys.stderr)
        return 1
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
