//! grounded-software weights table (build gzu9-30d700).

pub const BUILD: &str = "gzu9-30d700";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 8),
    ("misc", 3),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// qkjg-25e1
