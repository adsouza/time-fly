//! Which of the short pieces plays in the clouds, and when (owner, 2026-12-22: on the web the
//! clouds last quite a while, so a very short score plays while the fly is stuck in them, a
//! different one for each part of the world). [`super::music`] performs them.
//!
//! - **When.** While the opaque cloud waits for a region: at the end of a descent, in a hop held
//!   for its neighbour, and in a time jump ([`Navigation::reconstruct_since`]). A wait of about a
//!   second passes in silence; a piece that has begun plays for a few seconds at least, into the
//!   new region, so it is never just a blip.
//! - **Which.** The part of the world, and the age, that the fly is on its way to
//!   (`timefly_core::settlement::world_parts`), told as early as navigation knows it, so that the
//!   piece's recordings can come while the fly still descends ([`ahead`]).
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::RenderDir;
use timefly_core::region::grid::RegionSpec;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_flow::navigate::NavPhase;

use crate::region::navigate::Navigation;

/// How long the cloud must have held before a piece starts (s).
const PATIENCE_S: f64 = 1.0;
/// The least a piece plays for once it has started (s), before its fade.
const LEAST_S: f64 = 4.0;

/// Where, and when in the past, the next cloud would take the fly: the region that is on its way,
/// or else the region it is in, whose neighbours are the likeliest next. `None` over the globe
/// with no descent under way.
pub(super) fn ahead(nav: &Navigation, region: Option<&RegionSpec>) -> Option<(RenderDir, YearsBp)> {
    let here = region.map(|r| (r.center, r.snapshot));
    match nav.phase {
        NavPhase::Diving {
            target, snapshot, ..
        } => Some((target, snapshot)),
        NavPhase::ChangingSnapshot { requested, to, .. } => Some((requested, to)),
        NavPhase::Hopping { centre, .. } => here.map(|(_, snapshot)| (centre, snapshot)),
        NavPhase::Globe => nav.approach.map(|a| (a.centre, a.snapshot)),
        NavPhase::Emerging { .. } | NavPhase::Flying | NavPhase::Climbing { .. } => here,
    }
}

/// When the piece now playing in the cloud began.
#[derive(Default, Debug)]
pub(super) struct Interlude {
    since_s: Option<f64>,
}

impl Interlude {
    /// Whether no piece plays.
    pub(super) fn idle(&self) -> bool {
        self.since_s.is_none()
    }

    /// Whether a piece plays at `now_s`, in a cloud that has held since `held_since_s` (`None` out
    /// of it). `possible` is whether one could: its recordings are there, and the ambient sound is
    /// on.
    pub(super) fn plays(&mut self, held_since_s: Option<f64>, now_s: f64, possible: bool) -> bool {
        let begins = held_since_s.is_some_and(|held| now_s - held >= PATIENCE_S);
        self.since_s = match self.since_s {
            _ if !possible => None,
            Some(since) if held_since_s.is_none() && now_s - since >= LEAST_S => None,
            None if begins => Some(now_s),
            since => since,
        };
        !self.idle()
    }
}

/// Each part's piece in [`timefly_score::clouds`].
const PIECES: [(WorldPart, &str); 31] = [
    (WorldPart::WestAfrica, "west_africa"),
    (WorldPart::SouthernAfrica, "southern_africa"),
    (WorldPart::MiddleEast, "middle_east"),
    (WorldPart::Steppe, "steppe"),
    (WorldPart::NorthIndia, "north_india"),
    (WorldPart::Bengal, "bengal"),
    (WorldPart::SouthIndia, "south_india"),
    (WorldPart::Himalaya, "himalaya"),
    (WorldPart::China, "china"),
    (WorldPart::JapanKorea, "japan_korea"),
    (WorldPart::SoutheastAsia, "southeast_asia"),
    (WorldPart::IslandSoutheastAsia, "island_southeast_asia"),
    (WorldPart::NorthernEurope, "northern_europe"),
    (WorldPart::Mediterranean, "mediterranean"),
    (WorldPart::EasternEurope, "eastern_europe"),
    (WorldPart::Inuit, "inuit"),
    (WorldPart::NorthAmericaFirst, "north_america_first"),
    (WorldPart::NorthAmerica, "north_america"),
    (WorldPart::MesoamericaFirst, "mesoamerica_first"),
    (WorldPart::AndesFirst, "andes_first"),
    (WorldPart::LowlandsFirst, "lowlands_first"),
    (WorldPart::CentralAmerica, "central_america"),
    (WorldPart::Caribbean, "caribbean"),
    (WorldPart::Andes, "andes"),
    (WorldPart::Brazil, "brazil"),
    (WorldPart::Plains, "plains"),
    (WorldPart::Australia, "australia"),
    (WorldPart::Pacific, "pacific"),
    (WorldPart::Ice, "ice"),
    (WorldPart::FirstPeople, "first_people"),
    (WorldPart::Beasts, "beasts"),
];

/// The name of the part's piece in [`timefly_score::clouds`].
pub(super) fn piece(part: WorldPart) -> &'static str {
    let found = PIECES.iter().find(|(of, _)| *of == part);
    found
        .map(|&(_, name)| name)
        .expect("every part has a piece (tested)")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::settlement::world_parts::world_part;
    use timefly_score::clouds;

    use super::*;

    #[test]
    fn a_short_wait_is_silent_and_a_piece_is_never_a_blip() {
        let mut interlude = Interlude::default();
        // The cloud held from 10 s; its region came at 11.5 s.
        assert!(!interlude.plays(Some(10.0), 10.9, true));
        assert!(interlude.plays(Some(10.0), 11.0, true));
        assert!(interlude.plays(None, 11.5, true));
        assert!(interlude.plays(None, 14.9, true));
        assert!(!interlude.plays(None, 15.0, true));
        // A long wait: it stops with the wait.
        assert!(interlude.plays(Some(20.0), 21.0, true));
        assert!(interlude.plays(Some(20.0), 60.0, true));
        assert!(!interlude.plays(None, 60.1, true));
        // Recordings that come late start late, but not once the cloud has cleared.
        assert!(!interlude.plays(Some(70.0), 75.0, false));
        assert!(interlude.plays(Some(70.0), 76.0, true));
        assert!(!interlude.plays(Some(70.0), 76.1, false), "switched off");
        assert!(!interlude.plays(None, 80.0, true));
    }

    #[test]
    fn it_looks_ahead_to_the_region_that_comes_next() {
        let at = |lat, lon| geo_to_render(latlon_to_geo(lat, lon));
        let (kyoto, lima) = (at(35.0, 135.8), at(-12.0, -77.0));
        let (now, then) = (YearsBp(0.0), YearsBp(66.0e6));
        let region = RegionSpec::new(kyoto, now, 1);
        let mut nav = Navigation::default();
        assert_eq!(ahead(&nav, None), None, "over the globe");
        nav.approach = Some(timefly_flow::navigate::Approach {
            centre: lima,
            snapshot: then,
            since_s: 0.0,
        });
        assert_eq!(ahead(&nav, None), Some((lima, then)), "a descent");
        nav.approach = None;
        nav.phase = NavPhase::Diving {
            target: lima,
            snapshot: now,
            since_s: 0.0,
            started: true,
        };
        assert_eq!(ahead(&nav, None), Some((lima, now)));
        nav.phase = NavPhase::Flying;
        assert_eq!(ahead(&nav, Some(&region)), Some((kyoto, now)));
        nav.phase = NavPhase::ChangingSnapshot {
            fade: timefly_flow::navigate::Fade::new(1.0),
            to: then,
            requested: kyoto,
            agl_m: 100.0,
            generated: false,
            placed: false,
        };
        assert_eq!(ahead(&nav, Some(&region)), Some((kyoto, then)), "a jump");
    }

    #[test]
    fn every_part_of_the_world_has_a_piece_of_its_own() {
        // One place for each part today or in the past.
        let places = [
            (12.65, -8.0, 0.0),
            (-17.8, 31.0, 0.0),
            (30.0, 31.2, 0.0),
            (47.9, 106.9, 0.0),
            (28.6, 77.2, 0.0),
            (22.6, 88.4, 0.0),
            (13.1, 80.3, 0.0),
            (27.7, 85.3, 0.0),
            (39.9, 116.4, 0.0),
            (35.7, 139.7, 0.0),
            (13.75, 100.5, 0.0),
            (-7.8, 110.4, 0.0),
            (51.5, -0.1, 0.0),
            (41.9, 12.5, 0.0),
            (50.4, 30.5, 0.0),
            (41.9, -87.6, 1000.0),
            (41.9, -87.6, 0.0),
            (64.2, -51.7, 0.0),
            (20.7, -88.6, 1000.0),
            (14.6, -90.5, 0.0),
            (-13.5, -72.0, 1000.0),
            (-13.5, -72.0, 0.0),
            (-3.1, -60.0, 1000.0),
            (-3.1, -60.0, 0.0),
            (23.1, -82.4, 0.0),
            (-34.6, -58.4, 0.0),
            (-33.9, 151.2, 0.0),
            (-17.7, -149.4, 0.0),
            (-80.0, 0.0, 0.0),
            (51.5, -0.1, 12_000.0),
            (51.5, -0.1, 66.0e6),
        ];
        let played: BTreeSet<&str> = places
            .map(|(lat, lon, age)| piece(world_part(latlon_to_geo(lat, lon), YearsBp(age))))
            .into();
        assert_eq!(played, clouds::names().collect());
    }
}
