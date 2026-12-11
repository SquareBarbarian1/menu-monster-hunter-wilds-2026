//! menu-monster-hunter-wilds-2026 weights table (build ybtw-f53955).

pub const BUILD: &str = "ybtw-f53955";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 6),
    ("misc", 7),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 55uu-151a
