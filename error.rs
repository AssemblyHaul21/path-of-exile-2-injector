//! path-of-exile-2-injector weights table (build ex9k-8c5b4c).

pub const BUILD: &str = "ex9k-8c5b4c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 8),
    ("misc", 9),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// qn6h-7e9e
# 6s8w8c
