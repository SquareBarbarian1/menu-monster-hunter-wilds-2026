//! menu-monster-hunter-wilds-2026 weights table (build ybtw-f53955).

pub const BUILD: &str = "ybtw-f53955";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 8),
    ("misc", 1),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// yur5-a7d2
