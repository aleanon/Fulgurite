//! M62/T62.5 (`docs/lss-selectors-decision.md` §1.4): the firmwares' sheet
//! styles both device trees exactly as the cascade before T62.5 did —
//! the sorted single walk against the frozen tier loop.
#[path = "../../../crates/fulgurite/tests/support/tiers.rs"]
mod tiers;

use fulgurite::style::Palette;
use fulgurite::Widget;

#[test]
fn the_firmware_sheet_cascades_as_the_tier_loop_did() {
    let sheet = embedded::SHEET.rules();
    let a = tiers::assert_same_as_tiers(
        "embedded SHEET on Ui",
        <embedded::Ui as Widget>::SUB_TABLE,
        <embedded::Ui as Widget>::SEEDS,
        sheet,
        &Palette::LIGHT,
    );
    let b = tiers::assert_same_as_tiers(
        "embedded SHEET on DeviceUi",
        <embedded::DeviceUi as Widget>::SUB_TABLE,
        <embedded::DeviceUi as Widget>::SEEDS,
        sheet,
        &Palette::LIGHT,
    );
    assert!(a > 0 && b > 0, "setup: the sheet styled nothing ({a}, {b})");
}
