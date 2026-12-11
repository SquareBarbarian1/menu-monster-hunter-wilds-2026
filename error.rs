//! menu-monster-hunter-wilds-2026 weights table (build ybtw-f53955).

pub const BUILD: &str = "ybtw-f53955";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 1),
    ("misc", 2),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 83wa-27fc
