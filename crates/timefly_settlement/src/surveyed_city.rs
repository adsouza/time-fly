//! How densely the present-day survey says a city is built, for the districts generated round its
//! buildings.
//!
//! GHSL's built share saturates over a small city's whole middle, so central Kitchener was laid as
//! a packed core as Toronto's is: made-up terraces stood in the gaps between its real houses, on
//! pale paving, though roofs cover a sixth of its ground (Tony's report, 2026-12-22). The
//! surveyed roofs themselves tell the two apart.
use std::collections::HashMap;

use bevy_math::DVec2;
use timefly_core::settlement::architecture::brownstone_share;
use timefly_core::settlement::city::fabric::{District, Surface, garden_suburbs};
use timefly_core::settlement::{OrientedRect, Site, SiteOrigin, Style};

/// The cells (m) the surveyed roofs are summed over.
const CELL_M: f64 = 50.0;
/// No generated city building stands within about this far (m) of a surveyed one: the survey
/// knows its own gaps (a yard, a car park, a square). A real hole in it, such as a quarter no map
/// has drawn yet, is wider, and keeps its filler.
const SURVEYED_REACH_M: f64 = 150.0;
/// A laid core whose surveyed roofs cover less of its built ground than this is garden suburb.
/// Over the nine 1 km squares (a district's side) round a city's middle, 2026-12-22: 0.13 to 0.25
/// in Kitchener and 0.11 to 0.20 in Waterloo; the middle square of Berlin and Houston has 0.28, of
/// Paris 0.38, of Toronto 0.46 and of Manhattan 0.54.
const CORE_ROOF_SHARE: f64 = 0.25;
/// Under this there is hardly a building to judge by: a hole in the survey, or a rail yard.
const LEAST_ROOF_SHARE: f64 = 0.02;

/// The ground area (m²) of the present-day surveyed buildings, by [`CELL_M`] cell of the region.
#[derive(Debug, Default, Clone)]
pub struct SurveyedRoofs(HashMap<(i32, i32), f64>);

impl SurveyedRoofs {
    /// Adds the ground-level building of footprint `f`, in the cell of its centre.
    pub fn insert(&mut self, f: &OrientedRect) {
        *self.0.entry(cell(DVec2::from(f.centre))).or_default() += 4.0 * f.half[0] * f.half[1];
    }

    /// Whether a surveyed building stands within about [`SURVEYED_REACH_M`] of `p`.
    pub fn near(&self, p: [f64; 2]) -> bool {
        if self.0.is_empty() {
            return false;
        }
        let (x, z) = cell(DVec2::from(p));
        let n = (SURVEYED_REACH_M / CELL_M).ceil() as i32;
        (x - n..=x + n).any(|x| (z - n..=z + n).any(|z| self.0.contains_key(&(x, z))))
    }

    /// The share of district `d`'s built ground its surveyed roofs cover, the district centred
    /// on `centre` in the region and turned there by `turn` (its own turn and its site's).
    fn share(&self, d: &District, centre: DVec2, turn: f64) -> f64 {
        let built_m2 = f64::from(d.mask.count_ones()) * f64::from(d.cell_m).powi(2);
        if self.0.is_empty() || built_m2 <= 0.0 {
            return 0.0;
        }
        let half = 0.5 * d.side_m();
        let to_district = DVec2::from_angle(turn);
        let inside = |c: (i32, i32)| {
            let p = (DVec2::new(f64::from(c.0), f64::from(c.1)) + 0.5) * CELL_M;
            to_district.rotate(p - centre).abs().max_element() < half
        };
        let reach = half * std::f64::consts::SQRT_2;
        let (lo, hi) = (cell(centre - reach), cell(centre + reach));
        let roofs: f64 = (lo.0..=hi.0)
            .flat_map(|x| (lo.1..=hi.1).map(move |z| (x, z)))
            .filter(|&c| inside(c))
            .filter_map(|c| self.0.get(&c))
            .sum();
        roofs / built_m2
    }
}

fn cell(p: DVec2) -> (i32, i32) {
    let c = (p / CELL_M).floor().as_ivec2();
    (c.x, c.y)
}

/// `site` as the present-day survey shows it: a compact district of a garden-suburb city whose
/// surveyed roofs stand well apart is laid as the suburbs round it are, on lawns; any other site
/// is unchanged. `centre` is its place in the region, `turn` its frame's turn there, `lat` and
/// `lon` its place on Earth, `year` the calendar year.
pub fn as_surveyed(
    site: Site,
    roofs: &SurveyedRoofs,
    centre: DVec2,
    turn: f64,
    [lat, lon]: [f64; 2],
    year: f64,
) -> Site {
    let SiteOrigin::Fabric(d) = site.origin else {
        return site;
    };
    let plain = d.temple.is_none() && d.bazaars == 0 && !d.port && !d.carthage;
    if d.lanes == Surface::Garden
        || !plain
        || !garden_suburbs(site.style, year, d.per_ha)
        || !(LEAST_ROOF_SHARE..CORE_ROOF_SHARE).contains(&roofs.share(
            &d,
            centre,
            f64::from(d.turn) + turn,
        ))
        || brownstone_share(lat, lon, year) > 0.0
    {
        return site;
    }
    Site {
        style: Style::Metro,
        origin: SiteOrigin::Fabric(District {
            main: Surface::Garden,
            lanes: Surface::Garden,
            // Its real playgrounds, churches and stations are in the survey.
            play: None,
            hospital: None,
            worship: None,
            station: None,
            water_tower: false,
            ..d
        }),
        ..site
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::settlement::{KitId, Setting, Tier};

    const KITCHENER: [f64; 2] = [43.4437, -80.4925];
    const NOW: f64 = 2026.0;

    fn core_district() -> District {
        District {
            mask: (1 << 25) - 1,
            core: 230,
            cell_m: 100.,
            turn: 0.3,
            per_ha: 25.,
            main: Surface::Macadam,
            lanes: Surface::Macadam,
            temple: None,
            bazaars: 0,
            port: false,
            carthage: false,
            atlas: None,
            play: None,
            hospital: None,
            worship: Some(timefly_core::settlement::architecture::Design::Factory),
            station: None,
            water_tower: true,
            homesteads: false,
        }
    }

    fn site(d: District, style: Style) -> Site {
        Site {
            origin: SiteOrigin::Fabric(d),
            tier: Tier::Town,
            kit: KitId(0),
            centre: geo_to_render(latlon_to_geo(KITCHENER[0], KITCHENER[1])),
            seed: 7,
            buildings: 300,
            city: false,
            farming: false,
            platform_top_m: None,
            setting: Setting::OPEN,
            style,
            room_m: None,
        }
    }

    /// Houses of `area_m2` every 25 m over a 1 km square round `centre`.
    fn houses(centre: DVec2, area_m2: f64) -> SurveyedRoofs {
        let mut roofs = SurveyedRoofs::default();
        for i in -20..20 {
            for j in -20..20 {
                let at = centre + (DVec2::new(f64::from(i), f64::from(j)) + 0.5) * 25.0;
                roofs.insert(&OrientedRect {
                    centre: at.to_array(),
                    half: [area_m2.sqrt() / 2.0; 2],
                    yaw: 0.4,
                });
            }
        }
        roofs
    }

    fn lanes(site: &Site) -> Surface {
        match site.origin {
            SiteOrigin::Fabric(d) => d.lanes,
            _ => unreachable!(),
        }
    }

    #[test]
    fn a_loosely_built_core_is_laid_as_garden_suburb_and_a_packed_one_is_not() {
        let at = DVec2::new(3_000.0, -7_000.0);
        let lay = |share: f64, style, year| {
            let site = site(core_district(), style);
            as_surveyed(site, &houses(at, share * 625.0), at, 0.2, KITCHENER, year)
        };
        let kitchener = lay(0.17, Style::Metro, NOW);
        assert_eq!(lanes(&kitchener), Surface::Garden);
        assert!(crate::suburbs::district(&kitchener).is_some_and(|d| {
            d.main == Surface::Garden && d.worship.is_none() && !d.water_tower
        }));
        // Toronto's or Paris's roofs, a hole in the survey, an old town and a past year.
        for (share, style, year) in [
            (0.36, Style::Metro, NOW),
            (0.005, Style::Metro, NOW),
            (0.17, Style::Medina, NOW),
            (0.17, Style::Metro, 1929.0),
        ] {
            assert_eq!(
                lanes(&lay(share, style, year)),
                Surface::Macadam,
                "{share} {year}"
            );
        }
    }

    #[test]
    fn a_core_no_survey_reaches_or_with_a_plan_of_its_own_keeps_it() {
        let at = DVec2::ZERO;
        let roofs = houses(at, 0.17 * 625.0);
        let lay = |d, roofs: &SurveyedRoofs| {
            lanes(&as_surveyed(
                site(d, Style::Metro),
                roofs,
                at,
                0.0,
                KITCHENER,
                NOW,
            ))
        };
        assert_eq!(lay(core_district(), &roofs), Surface::Garden);
        assert_eq!(
            lay(core_district(), &SurveyedRoofs::default()),
            Surface::Macadam
        );
        let port = District {
            port: true,
            ..core_district()
        };
        assert_eq!(lay(port, &roofs), Surface::Macadam);
        let crowded = District {
            per_ha: 300.0,
            ..core_district()
        };
        assert_eq!(lay(crowded, &roofs), Surface::Macadam);
    }

    #[test]
    fn the_share_counts_only_the_built_ground_of_the_turned_district() {
        let at = DVec2::new(-900.0, 400.0);
        let roofs = houses(at, 0.2 * 625.0);
        let d = core_district();
        for turn in [0.0, 0.5, 1.3] {
            let share = roofs.share(&d, at, turn);
            assert!((share - 0.2).abs() < 0.02, "{turn}: {share}");
        }
        // Half its cells water: the same roofs stand on half the ground.
        let half = District {
            mask: (1 << 12) - 1,
            ..d
        };
        assert!((roofs.share(&half, at, 0.0) - 0.2 * 25.0 / 12.0).abs() < 0.04);
        assert_eq!(roofs.share(&d, at + 5_000.0, 0.0), 0.0);
    }

    #[test]
    fn a_surveyed_building_is_near_across_a_block_but_not_across_a_hole_in_the_survey() {
        let mut roofs = SurveyedRoofs::default();
        assert!(!roofs.near([0.0, 0.0]));
        roofs.insert(&OrientedRect {
            centre: [-10.0, 20.0],
            half: [6.0, 8.0],
            yaw: 0.0,
        });
        assert!(roofs.near([120.0, 20.0]));
        assert!(roofs.near([-10.0, -120.0]));
        assert!(!roofs.near([260.0, 20.0]));
    }
}
