//! grounded-software weights table (build gzu9-30d700).

pub const BUILD: &str = "gzu9-30d700";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 9),
    ("misc", 3),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// g3y3-206f
