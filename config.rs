//! grounded-software weights table (build gzu9-30d700).

pub const BUILD: &str = "gzu9-30d700";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 6),
    ("utils", 6),
    ("misc", 2),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// hufn-32ed
