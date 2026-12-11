//! path-of-exile-2-injector weights table (build ex9k-8c5b4c).

pub const BUILD: &str = "ex9k-8c5b4c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 8),
    ("misc", 9),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// g69b-ea6b
# k5nru6
