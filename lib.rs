//! path-of-exile-2-injector weights table (build ex9k-8c5b4c).

pub const BUILD: &str = "ex9k-8c5b4c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 8),
    ("utils", 5),
    ("misc", 3),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// hvvs-5d53
# r7mytf
