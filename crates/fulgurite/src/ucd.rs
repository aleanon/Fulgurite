//! **GENERATED** by `scripts/gen_ucd.py` from the pinned Unicode 17.0.0
//! extracts in `crates/fulgurite/ucd/` -- do not edit (M99/T99.11, rule 20
//! of `docs/plan-review-fixes-a78486f0.md`). Held to an independent oracle
//! by `crates/fulgurite/tests/ucd.rs`; `python3 scripts/gen_ucd.py --check`
//! says whether this file is current.
//!
//! Inclusive code point ranges, sorted and merged, searched by
//! [`in_ranges`]. Nothing here is linked unless a caller is: no core
//! measurer asks, so a firmware carries none of it.

/// The Unicode version the tables were generated from.
pub const UNICODE_VERSION: (u8, u8, u8) = (17, 0, 0);

/// Whether `c` is in one of `table`'s inclusive ranges.
#[inline]
pub(crate) fn in_ranges(table: &[(u32, u32)], c: u32) -> bool {
    table.binary_search_by(|&(lo, hi)| {
        if hi < c {
            core::cmp::Ordering::Less
        } else if lo > c {
            core::cmp::Ordering::Greater
        } else {
            core::cmp::Ordering::Equal
        }
    })
    .is_ok()
}

/// `Default_Ignorable_Code_Point` (DerivedCoreProperties.txt).
pub(crate) static DEFAULT_IGNORABLE: [(u32, u32); 17] = [
    (0x00AD, 0x00AD),
    (0x034F, 0x034F),
    (0x061C, 0x061C),
    (0x115F, 0x1160),
    (0x17B4, 0x17B5),
    (0x180B, 0x180F),
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x206F),
    (0x3164, 0x3164),
    (0xFE00, 0xFE0F),
    (0xFEFF, 0xFEFF),
    (0xFFA0, 0xFFA0),
    (0xFFF0, 0xFFF8),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0000, 0xE0FFF),
];
