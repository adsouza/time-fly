//! The approach ledger pairs dated route evidence with approximate alignments.
//! Feed it through the same overlap, grading and reservation code as dated packs.
use super::{Road, SITE_REACH_M, SettlementSource, SettlementTileKey};
use std::{collections::HashMap, sync::LazyLock};

static ROUTES: LazyLock<HashMap<String, Vec<Road>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../../data/landmarks/sites/bridge_routes/roads.json"
    ))
    .expect("dated bridge approaches")
});

pub(in crate::settlement) fn routes(
    source: &SettlementSource,
    key: SettlementTileKey,
    year: f64,
) -> Vec<&'static Road> {
    if year >= f64::from(timefly_core::deep_time::PRESENT_YEAR_CE) {
        return Vec::new();
    }
    source
        .works
        .landmarks()
        // Include the same road halo as the pack reader. The longest
        // reconstructed approach extends less than 500 m past the model.
        .filter(|p| key.distance_m(p.centre) <= p.half.length() + SITE_REACH_M + 500.)
        .flat_map(|p| ROUTES.get(&p.entry.id).into_iter().flatten())
        .filter(|road| road.start <= year && year < road.end)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_victoria_falls_road_follows_the_widening_and_hands_off_at_present() {
        use crate::settlement::tiles::mapped_neighbour_tests::flat_source_at;
        let mut source = flat_source_at(-17.928294, 25.8571538, 760.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let nearby = |year| routes(&source, key, year).len();
        assert_eq!(nearby(1929.), 0);
        assert_eq!(nearby(1930.), 2);
        assert_eq!(nearby(2025.), 2);
        assert_eq!(nearby(2026.), 0);
        assert!(routes(&source, SettlementTileKey { ix: 6, iz: 6 }, 1930.).is_empty());
        source.works = Default::default();
        assert!(routes(&source, key, 1930.).is_empty());
    }

    #[test]
    fn the_old_bridge_has_no_approach_during_the_mostar_gap() {
        let roads = &ROUTES["crossing-stari-most"];
        let count = |y| roads.iter().filter(|r| r.start <= y && y < r.end).count();
        assert_eq!(count(1992.), 2);
        assert_eq!(count(1993.), 0);
        assert_eq!(count(2004.), 2);
    }

    #[test]
    fn dated_approaches_are_local_and_finish_before_the_modern_survey() {
        let mut ids = std::collections::HashSet::new();
        let table = timefly_core::landmarks::table::shipped();
        for (id, roads) in ROUTES.iter() {
            let site = table.entries.iter().find(|e| &e.id == id).unwrap();
            let [lat, lon] = site.anchor;
            for r in roads {
                assert!(ids.insert(r.id));
                assert!(r.start < r.end && r.end <= 2026.);
                assert!(r.width > 0. && r.crossing == 0 && r.conjectural == 1);
                assert!(r.points.len() >= 2 && r.points.windows(2).all(|p| p[0] != p[1]));
                for &[x, y] in &r.points {
                    assert!(
                        (f64::from(y) * 1e-7 - lat).abs() < 0.08
                            && (f64::from(x) * 1e-7 - lon).abs() < 0.12,
                        "{id}"
                    );
                }
            }
        }
    }
}
