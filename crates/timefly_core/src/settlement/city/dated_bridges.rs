//! The bridges with a known opening year: which of today's mapped bridge pieces they are, so that a
//! past date draws the dated bridge in their place, from the year it opened.
//! `tools/bakers/bake_dated_bridges.py` writes the table: bridges and years from Wikidata (CC0),
//! lines © OpenStreetMap contributors (ODbL 1.0).

use std::sync::LazyLock;

use super::stone_streets::key;

/// The table's path under `data/`.
pub const TABLE: &str = "roads/bridges.json";

#[derive(serde::Deserialize)]
struct Pieces {
    /// The [`key`]s of today's mapped pieces that the rows stand for, in order, each as its
    /// difference from the last.
    pieces: Vec<u32>,
}

static PIECES: LazyLock<Box<[u32]>> = LazyLock::new(|| {
    let table: Pieces =
        serde_json::from_str(crate::packed::packed_text!("roads/bridges.json")).expect("bridges");
    table
        .pieces
        .iter()
        .scan(0_u32, |at, step| {
            *at += step;
            Some(*at)
        })
        .collect()
});

/// Whether the piece of today's street `id` that starts at `first` (longitude and latitude in
/// ten-millionths of a degree) is part of a bridge with a known opening year.
pub fn dated_bridge(id: u64, first: [i32; 2]) -> bool {
    PIECES.binary_search(&key(id, first)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pieces_read_back_in_order() {
        assert!(PIECES.len() > 1_000 && PIECES.windows(2).all(|k| k[0] < k[1]));
        assert!(!dated_bridge(0, [0, 0]));
    }
}
