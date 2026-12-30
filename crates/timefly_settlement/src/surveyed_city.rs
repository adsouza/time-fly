//! How densely the present-day survey says a city is built, for the districts generated round its
//! buildings.
//!
//! GHSL's built share saturates over a small city's whole middle, so central Kitchener was laid as
//! a packed core as Toronto's is: made-up terraces stood in the gaps between its real houses, on
//! pale paving, though roofs cover a sixth of its ground (Tony's report, 2026-12-22). The
//! surveyed roofs themselves tell the two apart.
use timefly_core::cell_map::CellMap;
use timefly_core::deep_time::YearCe;

use bevy_math::DVec2;
use timefly_core::settlement::architecture::{brownstone_share, rowhouse_at};
use timefly_core::settlement::city::fabric::{District, Surface, garden_suburbs};
use timefly_core::settlement::{OrientedRect, Site, SiteOrigin, Style};

/// The cells (m) the surveyed roofs are summed over.
const CELL_M: f64 = 50.0;
/// Inside the survey's windows no generated city building stands within about this far (m) of a
/// surveyed one: the survey knows its own gaps (a yard, a car park, a square). A real hole in it,
/// such as a quarter no map has drawn yet, is wider, and keeps its filler. Past a window's edge
/// the survey stops and the city goes on, right up to the last surveyed house.
const SURVEYED_REACH_M: f64 = 150.0;
/// How far (m) round a district's middle its city's density is measured: far enough that the
/// districts of one town's centre agree. Judged each by its own square kilometre, Kitchener's
/// met in a ruler-straight line between lawn and paving (render, 2026-12-22).
const TOWN_REACH_M: f64 = 1_500.0;
/// The coarse squares, in [`CELL_M`] cells a side, that count only if something stands in them: a
/// harbour or a park beside a packed centre doesn't thin it.
const SQUARE_CELLS: i32 = 5;
/// The least share of a coarse square its roofs cover for it to count.
const SQUARE_BUILT_SHARE: f64 = 0.005;
/// A laid core whose surveyed roofs cover less of the built ground round it than this is garden
/// suburb. Round nine points of each centre, 2026-12-22: 0.15 to 0.19 in Kitchener and 0.11 to
/// 0.17 in Waterloo; at least 0.25 in Berlin, 0.31 in Toronto, 0.38 in Paris, 0.39 in Manhattan.
const CORE_ROOF_SHARE: f64 = 0.21;

/// The ground area (m²) of the present-day surveyed buildings, by [`CELL_M`] cell of the region.
#[derive(Debug, Default, Clone)]
pub struct SurveyedRoofs(CellMap<(i32, i32), f64>);

impl SurveyedRoofs {
    /// Adds the ground-level building of footprint `f`, in the cell of its centre.
    pub fn insert(&mut self, f: &OrientedRect) {
        *self.0.entry(cell(DVec2::from(f.centre))).or_default() += 4.0 * f.half[0] * f.half[1];
    }

    /// Whether a surveyed building stands within about [`SURVEYED_REACH_M`] of `p`.
    pub fn near(&self, p: [f64; 2]) -> bool {
        self.within(p, SURVEYED_REACH_M)
    }

    /// Whether a surveyed building stands within about `reach_m` of `p`, to a cell.
    fn within(&self, p: [f64; 2], reach_m: f64) -> bool {
        if self.0.is_empty() {
            return false;
        }
        let (x, z) = cell(DVec2::from(p));
        let n = (reach_m / CELL_M).ceil() as i32;
        (x - n..=x + n).any(|x| (z - n..=z + n).any(|z| self.0.contains_key(&(x, z))))
    }

    /// The share of the built ground within [`TOWN_REACH_M`] of `centre` its surveyed roofs cover,
    /// if any of it is built.
    fn share(&self, centre: DVec2) -> Option<f64> {
        let side_m = f64::from(SQUARE_CELLS) * CELL_M;
        let square_m2 = side_m * side_m;
        let (lo, hi) = (
            ((centre - TOWN_REACH_M) / side_m).floor().as_ivec2(),
            ((centre + TOWN_REACH_M) / side_m).floor().as_ivec2(),
        );
        let roofs_m2 = |x: i32, z: i32| -> f64 {
            (x * SQUARE_CELLS..(x + 1) * SQUARE_CELLS)
                .flat_map(|x| (z * SQUARE_CELLS..(z + 1) * SQUARE_CELLS).map(move |z| (x, z)))
                .filter_map(|c| self.0.get(&c))
                .sum()
        };
        let (mut roofs, mut squares) = (0.0, 0.0);
        for (x, z) in (lo.x..=hi.x).flat_map(|x| (lo.y..=hi.y).map(move |z| (x, z))) {
            let middle = (DVec2::new(f64::from(x), f64::from(z)) + 0.5) * side_m;
            let built = roofs_m2(x, z);
            if middle.distance(centre) <= TOWN_REACH_M && built > SQUARE_BUILT_SHARE * square_m2 {
                roofs += built;
                squares += 1.0;
            }
        }
        (squares > 0.0).then(|| roofs / (squares * square_m2))
    }
}

fn cell(p: DVec2) -> (i32, i32) {
    let c = (p / CELL_M).floor().as_ivec2();
    (c.x, c.y)
}

/// `site` as the present-day survey shows it: a compact district of a garden-suburb city whose
/// surveyed roofs stand well apart is laid as the suburbs round it are, on lawns; any other site
/// is unchanged, and so are the neighbourhoods of rowhouses, whose blocks are paved. Toronto's
/// bay-and-gable houses have gardens. `centre` is its place in the region, `lat` and `lon` its
/// place on Earth, `year` the calendar year.
pub fn as_surveyed(
    site: Site,
    roofs: &SurveyedRoofs,
    centre: DVec2,
    [lat, lon]: [f64; 2],
    year: YearCe,
) -> Site {
    let SiteOrigin::Fabric(d) = site.origin else {
        return site;
    };
    let plain = d.temple.is_none() && d.bazaars == 0 && !d.port && !d.carthage;
    if d.lanes == Surface::Garden
        || !plain
        || !garden_suburbs(site.style, year, d.per_ha)
        || !roofs.within(centre.to_array(), 0.5 * d.side_m())
        || !roofs
            .share(centre)
            .is_some_and(|share| share < CORE_ROOF_SHARE)
        || (brownstone_share(lat, lon, year) > 0.0 && !rowhouse_at(lat, lon).is_bay_and_gable())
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
            school: None,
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
            school: None,
            worship: Some(timefly_core::settlement::architecture::Design::Factory),
            station: None,
            water_tower: true,
            homesteads: false,
            compact: false,
            town: None,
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

    /// Houses of `area_m2` every 25 m over a 4 km square round `centre`.
    fn houses(centre: DVec2, area_m2: f64) -> SurveyedRoofs {
        let mut roofs = SurveyedRoofs::default();
        for i in -80..80 {
            for j in -80..80 {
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
            as_surveyed(site, &houses(at, share * 625.0), at, KITCHENER, year)
        };
        let kitchener = lay(0.17, Style::Metro, YearCe(NOW));
        assert_eq!(lanes(&kitchener), Surface::Garden);
        assert!(crate::suburbs::district(&kitchener).is_some_and(|d| {
            d.main == Surface::Garden && d.worship.is_none() && !d.water_tower
        }));
        // Toronto's or Paris's roofs, a hole in the survey, an old town and a past year.
        for (share, style, year) in [
            (0.36, Style::Metro, NOW),
            (0.001, Style::Metro, NOW),
            (0.17, Style::Medina, NOW),
            (0.17, Style::Metro, 1929.0),
        ] {
            assert_eq!(
                lanes(&lay(share, style, YearCe(year))),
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
                KITCHENER,
                YearCe(NOW),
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
    fn a_harbour_beside_a_packed_centre_does_not_thin_it() {
        let at = DVec2::new(-900.0, 400.0);
        let all = houses(at, 0.3 * 625.0);
        let share = |roofs: &SurveyedRoofs| roofs.share(at).unwrap();
        assert!((share(&all) - 0.3).abs() < 0.01, "{}", share(&all));
        // Water over everything east of the centre.
        let shore = SurveyedRoofs(
            all.0
                .into_iter()
                .filter(|&((x, _), _)| f64::from(x) * CELL_M < at.x)
                .collect(),
        );
        // The squares the shore cuts are part water; half the circle is.
        assert!((share(&shore) - 0.3).abs() < 0.04, "{}", share(&shore));
        assert_eq!(shore.share(at + 9_000.0), None);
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
