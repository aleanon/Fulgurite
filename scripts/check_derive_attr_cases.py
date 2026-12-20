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

A fourth cell, `misplaced` (M98/T98.22, R-m-agent-reload-macros-1): an
attribute is legal on every position of the item (the type, a field, a
variant, a variant's field), and a field-level `#[widget(column)]` or a
struct-level `#[state]` compiled and did nothing. Each derive names the
positions it reads in its `refuse_misplaced(..)` call, which this reads;
every other position of every declared attribute must name a case in
MISPLACED (it writes `#[name` and has a `.stderr`), and a position the
derive reads must name none, so a refusal dropped from the derive (a
position added to its list) is red here as well as in the `ui` test.

And every derive takes a raw-identifier field (M98/T98.23,
R-m-agent-reload-macros-2): `tests/ui/pass_raw_ident.rs` must hold, for
each `proc_macro_derive` the crate declares, an item deriving it whose
body writes an `r#` identifier, so a derive added later is held to it.

And every `#[app]` key that answers with the application's message needs
`msg = Type` named (M104/T104.7): the keys are read from the derive's own
list (`for (key, hook) in [("jobs", &jobs), ..]`), and each must have a
`tests/ui/fail_app_<key>_without_msg.rs` whose `.stderr` says so, so a key
added to that list without a case, or a case whose key left it, is red.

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

POSITIONS = {"Type": "type", "Field": "field", "Variant": "variant", "VariantField": "variant_field"}

# Per attribute, per position its derive does not read: the case that
# misplaces it there. Positions the derive reads are absent.
MISPLACED = {
    "widget": {"field": "fail_misplaced_static_tree", "variant": "fail_misplaced_static_tree",
               "variant_field": "fail_misplaced_static_tree"},
    "widget_id": {"type": "fail_widget_id_on_struct", "variant": "fail_enum_widget_attr",
                  "variant_field": "fail_misplaced_static_tree"},
    "widget_class": {"variant": "fail_misplaced_static_tree", "variant_field": "fail_misplaced_static_tree"},
    "reload": {"variant": "fail_misplaced_reload", "variant_field": "fail_misplaced_reload"},
    "app": {"field": "fail_misplaced_app", "variant": "fail_misplaced_app_enum",
            "variant_field": "fail_misplaced_app_enum"},
    "tree": {"type": "fail_misplaced_app", "variant": "fail_misplaced_app_enum",
             "variant_field": "fail_misplaced_app_enum"},
    "state": {"type": "fail_misplaced_app", "variant": "fail_misplaced_app_enum",
              "variant_field": "fail_misplaced_app_enum"},
    "bind": {"type": "fail_misplaced_app", "variant": "fail_misplaced_app_enum",
             "variant_field": "fail_misplaced_app_enum"},
}

REFUSE = re.compile(r"refuse_misplaced\(\s*&input\s*,\s*\"(\w+)\"\s*,\s*&\[(.*?)\]\s*,?\s*\)\s*\?", re.S)
READS = re.compile(r"\(\s*\"(\w+)\"\s*,\s*&\[([^\]]*)\]")

NEEDS_MSG = re.compile(r"for\s*\(\s*key\s*,\s*hook\s*\)\s*in\s*\[(.*?)\]\s*\{", re.S)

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
    # The misplaced cell: the positions each derive reads, from its call.
    reads = {}
    for m in REFUSE.finditer(src):
        for r in READS.finditer(m.group(2)):
            ps = {POSITIONS[p.strip().removeprefix("At::")] for p in r.group(2).split(",") if p.strip()}
            reads[(m.group(1), r.group(1))] = ps
    misplaced_cells = 0
    for attr, derives in sorted(declared.items()):
        for d in derives:
            got = reads.get((d, attr))
            if got is None:
                bad.append(f"`#[{attr}]` ({d}): the derive's `refuse_misplaced` call lists no positions for it")
                continue
            row = MISPLACED.get(attr, {})
            for pos in POSITIONS.values():
                case = row.get(pos)
                if pos in got:
                    if case is not None:
                        bad.append(f"`#[{attr}]` on {pos}: {d} reads it there, and MISPLACED names {case}: "
                                   f"the refusal was dropped, or the row is stale")
                    continue
                misplaced_cells += 1
                if case is None:
                    bad.append(f"`#[{attr}]` on {pos}: {d} does not read it there, and no misplaced case refuses it")
                    continue
                rs, stderr = UI / f"{case}.rs", UI / f"{case}.stderr"
                if not rs.exists() or not stderr.exists():
                    bad.append(f"`#[{attr}]` misplaced on {pos}: {case}.rs or its .stderr is missing")
                elif not re.search(r"#\[\s*" + re.escape(attr) + r"\b", rs.read_text(encoding="utf-8")):
                    bad.append(f"`#[{attr}]` misplaced on {pos}: {case}.rs never writes `#[{attr}`")
    # Every derive takes a raw identifier: an item deriving it, in the pass
    # case, whose body writes one.
    raw = UI / "pass_raw_ident.rs"
    raw_text = raw.read_text(encoding="utf-8") if raw.exists() else ""
    derives_declared = sorted({d for ds in declared.values() for d in ds})
    for d in derives_declared:
        item = re.compile(r"#\[\s*derive\s*\(([^)]*)\)\s*\][^{;]*\{([^}]*)\}", re.S)
        if not any(re.search(r"\b" + d + r"\b", m.group(1)) and "r#" in m.group(2) for m in item.finditer(raw_text)):
            bad.append(f"pass_raw_ident.rs has no raw-identifier item deriving `{d}`")
    for attr in sorted(set(MISPLACED) - set(declared)):
        bad.append(f"`#[{attr}]` has a misplaced row but no derive declares it: a stale row")
    # The `#[app]` keys that need `msg = Type`: each has its refusal case.
    m = NEEDS_MSG.search(src)
    needs_msg = re.findall(r'\(\s*"(\w+)"\s*,', m.group(1)) if m else []
    for key in needs_msg:
        case = f"fail_app_{key}_without_msg"
        rs, stderr = UI / f"{case}.rs", UI / f"{case}.stderr"
        if not rs.exists() or not stderr.exists():
            bad.append(f"`#[app({key} = ..)]` needs `msg`, and {case}.rs or its .stderr is missing")
        elif f"`#[app({key} = ..)]` needs `msg = Type`" not in stderr.read_text(encoding="utf-8"):
            bad.append(f"`#[app({key} = ..)]`: {case}.stderr does not say it needs `msg = Type`")
    for rs in sorted(UI.glob("fail_app_*_without_msg.rs")):
        key = rs.stem.removeprefix("fail_app_").removesuffix("_without_msg")
        # `apply` is refused by its own arm (`(None, Some(p))`), not the loop.
        if key not in needs_msg and f"`#[app({key} = ..)]` needs `msg = Type`" not in src:
            bad.append(f"{rs.name} names `{key}`, which the derive no longer refuses without `msg`: a stale case")
    for b in bad:
        print(f"derive-attr-cases: {b}")
    cells = sum(1 for a in declared if a in CASES for k in KINDS)
    flags = sum(1 for a in declared if CASES.get(a, {}).get("empty") == FLAG)
    print(f"derive-attr-cases: {len(declared)} attributes declared by {len(set(DERIVE.findall(src)))} derives "
          f"({', '.join(sorted(declared))}); {cells} cells, {flags} of them a bare flag's empty; "
          f"{misplaced_cells} misplaced cells over {len(reads)} read lists; {len(needs_msg)} `#[app]` keys "
          f"needing `msg` ({', '.join(needs_msg)}); raw identifiers for "
          f"{', '.join(derives_declared)}; {len(bad)} missing or wrong (bound 0)")
    # Positive control: a parse that found no derive would pass.
    if len(declared) < 8:
        print(f"derive-attr-cases: read {len(declared)} attributes -- the parse is blind", file=sys.stderr)
        return 1
    if len(needs_msg) < 2:
        print(f"derive-attr-cases: read {len(needs_msg)} keys needing `msg` -- the parse is blind", file=sys.stderr)
        return 1
    if len(reads) < len(declared):
        print(f"derive-attr-cases: read {len(reads)} position lists for {len(declared)} attributes -- the parse is blind",
              file=sys.stderr)
        return 1
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
